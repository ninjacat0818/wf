mod job_run_result;

// internal
use super::error::RunnerResult;
use super::rhai_runtime::RHAI_ENGINE;
use super::step_runner::{StepRunResult, StepRunner};
use super::workflow_runner::WorkflowRunnerMeta;
pub use job_run_result::JobRunResult;

// crate
use hashbrown::HashMap;
use rand::{self, Rng};
use workflows_rs::{Job, StepId};

// std
use std::borrow::Cow;
use std::ops::Deref;
use std::sync::{Arc, Mutex};

pub struct JobRunner<'a> {
    job: &'a Job,
    scope: Arc<Mutex<rhai::Scope<'static>>>,
    meta: Arc<WorkflowRunnerMeta>,
}

impl<'a> JobRunner<'a> {
    pub fn new(
        job: &'a Job,
        scope: Arc<Mutex<rhai::Scope<'static>>>,
        meta: Arc<WorkflowRunnerMeta>,
    ) -> JobRunner<'a> {
        JobRunner { job, scope, meta }
    }
}

impl JobRunner<'_> {
    fn eval_if(&self) -> Result<bool, Box<rhai::EvalAltResult>> {
        self.job.r#if.as_ref().map_or(Ok(true), |job_if| {
            let scope = &mut self.scope.lock().unwrap();
            RHAI_ENGINE.eval_expression_with_scope::<bool>(scope, job_if.as_ref())
        })
    }

    fn eval_outputs(&self) -> Result<Option<rhai::Map>, Box<rhai::EvalAltResult>> {
        tracing::debug!("Evaluating job outputs: {:?}", self.job.outputs);
        self.job.outputs.as_ref().map_or(Ok(None), |job_outputs| {
            let mut evaluated = rhai::Map::new();
            let scope = &mut self.scope.lock().unwrap();
            for (key, expr) in job_outputs.iter() {
                tracing::debug!("Evaluating output - key: {}, expr: {}", key, expr);
                let value =
                    RHAI_ENGINE.eval_expression_with_scope::<rhai::Dynamic>(scope, expr.as_ref());
                tracing::debug!("Evaluated output - key: {}, value: {:?}", key, value);
                evaluated.insert(key.to_owned().into(), value?);
            }
            tracing::debug!("Evaluated job outputs: {:?}", evaluated);
            Ok(Some(evaluated))
        })
    }

    fn steps_id_filled(&self) -> impl Iterator<Item = workflows_rs::Step> {
        self.job.steps.clone().into_iter().map(|mut step| {
            step.id.get_or_insert_with(|| {
                let randam_id = rand::rng()
                    .sample_iter(rand::distr::Alphanumeric)
                    .take(8)
                    .map(char::from)
                    .collect::<String>();
                StepId::new(randam_id)
            });
            step
        })
    }

    fn insert_result_to_scope(&self, step_id: &StepId, result: &StepRunResult) {
        self.scope
            .lock()
            .unwrap()
            .get_mut("steps")
            .unwrap()
            .as_map_mut()
            .unwrap()
            .insert(step_id.deref().into(), result.into());
    }

    pub async fn run(&mut self) -> RunnerResult<JobRunResult> {
        if self.eval_if()? == false {
            tracing::debug!("Job condition not met, skipping job: {:?}", self.name);
            Ok(JobRunResult::skipped())
        } else {
            self.scope.lock().unwrap().push("steps", rhai::Map::new());
            for step in self.steps_id_filled() {
                let step_runner = StepRunner::new(&step, self.scope.clone(), self.meta.clone());
                let result = step_runner.run().await?;
                tracing::debug!("Completed step: {:?}", step.id);
                self.insert_result_to_scope(step.id.as_ref().unwrap(), &result);
            }
            Ok(JobRunResult::new(self.eval_outputs()?))
        }
    }
}

impl Deref for JobRunner<'_> {
    type Target = Job;

    fn deref(&self) -> &Self::Target {
        &self.job
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn it_works() {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .try_init();

        let raw_job = r#"name: Test Job
if: true
outputs:
  output1: '"output1_value"'
  output2: steps.step1.outputs.args
steps:
- id: step1
  uses: ../../target/wasm32-wasip2/debug/output.wasm
  args: ["arg1", "arg2"]
- name: Step 2
  if: steps.step1.outputs.args[0] == "arg1"
  uses: ../../target/wasm32-wasip2/debug/output.wasm
"#;

        let job = Job::try_from(raw_job).unwrap();
        let scope = Arc::new(Mutex::new(rhai::Scope::new()));
        let mut job_runner =
            super::JobRunner::new(&job, scope, Arc::new(WorkflowRunnerMeta::default()));
        let result = job_runner.run().await.unwrap();

        println!("JobRunResult: {:?}", result);

        match result.outputs {
            Some(ref map)
                if map.get("output1").map_or(false, |v| {
                    v.as_immutable_string_ref().unwrap().as_str() == "output1_value"
                }) && map.get("output2").map_or(false, |v| {
                    v.as_array_ref().map_or(false, |arr| {
                        arr.len() == 2
                            && arr[0].as_immutable_string_ref().unwrap().as_str() == "arg1"
                            && arr[1].as_immutable_string_ref().unwrap().as_str() == "arg2"
                    })
                }) => {}
            _ => panic!("Unexpected result: {:?}", result),
        }
    }
}
