mod workflow_run_result;

// internal
use super::error::RunnerResult;
use super::jobs_runner::{JobsRunResult, JobsRunner};
use super::rhai_runtime::RHAI_ENGINE;
use workflow_run_result::WorkflowRunResult;

// crate
use workflows_rs::Workflow;

// std
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Arc, Mutex, MutexGuard};

pub fn parse_raw_inputs(
    raw_inputs: &str,
) -> serde_json::Result<serde_json::Map<String, serde_json::Value>> {
    serde_json::from_str(raw_inputs)
}

#[derive(Debug, Default)]
pub struct WorkflowRunnerMeta {
    pub workflow_path: Option<PathBuf>,
}

pub struct WorkflowRunner<'a> {
    workflow: Cow<'a, Workflow>,
    meta: Arc<WorkflowRunnerMeta>,
}

impl<'a> WorkflowRunner<'a> {
    pub fn new(workflow: &'a Workflow) -> Self {
        WorkflowRunner {
            workflow: Cow::Borrowed(workflow),
            meta: Arc::new(WorkflowRunnerMeta::default()),
        }
    }

    async fn validate_inputs_async(
        &self,
        inputs: Option<&'a serde_json::Map<String, serde_json::Value>>,
    ) -> RunnerResult<()> {
        match self.inputs_validator_async().await {
            Some(validator) => match inputs {
                Some(inputs) => {
                    let value = serde_json::Value::Object(inputs.clone());
                    Ok(validator?.validate(&value)?)
                }
                None => Ok(validator?
                    .validate(&serde_json::json!({}))
                    .map_err(|e| e.to_owned())?),
            },
            None if inputs.is_some() => Err("This workflow does not accept inputs.".into()),
            None => Ok(()),
        }
    }

    fn new_scope(
        inputs: Option<&'a serde_json::Map<String, serde_json::Value>>,
    ) -> Result<Arc<Mutex<rhai::Scope<'static>>>, Box<rhai::EvalAltResult>> {
        Ok(Arc::new(Mutex::new({
            let mut scope = rhai::Scope::new();
            let value = inputs
                .map(|i| serde_json::Value::Object(i.clone()))
                .unwrap_or_default();
            let inputs = RHAI_ENGINE.parse_json(value.to_string(), true)?;
            scope.push("inputs", inputs);
            scope
        })))
    }

    fn push_job_results_to_scope(
        result: &JobsRunResult,
        scope: &mut MutexGuard<'_, rhai::Scope<'static>>,
    ) {
        let mut map = rhai::Map::new();
        for (job_name, result) in result.deref() {
            let mut inner = rhai::Map::new();
            if let Some(outputs) = &result.outputs {
                inner.insert("outputs".into(), outputs.clone().into());
            }
            map.insert(job_name.deref().into(), inner.into());
        }
        scope.push("jobs", map);
    }

    fn eval_outputs(
        &self,
        scope: &mut MutexGuard<'_, rhai::Scope<'static>>,
    ) -> Result<Option<rhai::Map>, Box<rhai::EvalAltResult>> {
        self.outputs.as_ref().map_or(Ok(None), |workflow_outputs| {
            let mut evaluated = rhai::Map::new();
            for (name, output) in workflow_outputs.iter() {
                let value = RHAI_ENGINE
                    .eval_expression_with_scope::<rhai::Dynamic>(scope, output.value.as_ref())?;
                evaluated.insert(name.deref().into(), value);
            }
            Ok(Some(evaluated))
        })
    }

    pub async fn run(
        &self,
        inputs: Option<&'a serde_json::Map<String, serde_json::Value>>,
    ) -> RunnerResult<WorkflowRunResult> {
        self.validate_inputs_async(inputs).await?;
        let scope = Self::new_scope(inputs)?;
        let mut jobs_runner = JobsRunner::new(&self.jobs, scope.clone(), self.meta.clone());
        let result = jobs_runner.run().await?;

        let scope = &mut scope.lock().unwrap();
        Self::push_job_results_to_scope(&result, scope);
        let evaluated = self.eval_outputs(scope)?;

        Ok(WorkflowRunResult::new(evaluated))
    }
}

impl Deref for WorkflowRunner<'_> {
    type Target = Workflow;

    fn deref(&self) -> &Self::Target {
        &self.workflow
    }
}

impl FromStr for WorkflowRunner<'_> {
    type Err = workflows_rs::Error;

    fn from_str(workflow: &str) -> Result<Self, Self::Err> {
        match url::Url::parse(workflow) {
            Ok(url) => Self::from_url(&url),
            Err(_) if workflow.contains('\n') => Self::from_yaml(workflow),
            Err(_) => Self::from_path(workflow),
        }
    }
}

impl<'a> WorkflowRunner<'a> {
    pub fn from_url(url: &url::Url) -> Result<WorkflowRunner<'a>, workflows_rs::Error> {
        unimplemented!("URL workflow loading is not implemented yet: {}", url);
    }

    pub fn from_yaml(yaml: &str) -> Result<WorkflowRunner<'a>, workflows_rs::Error> {
        Ok(WorkflowRunner {
            workflow: Cow::Owned(yaml.parse()?),
            meta: Arc::new(WorkflowRunnerMeta::default()),
        })
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<WorkflowRunner<'a>, workflows_rs::Error> {
        let workflow = Workflow::from_path(path.as_ref())?;
        Ok(WorkflowRunner {
            workflow: Cow::Owned(workflow),
            meta: Arc::new(WorkflowRunnerMeta {
                workflow_path: Some(path.as_ref().canonicalize()?),
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn it_works() {
        let raw_workflow = r#"name: Test Workflow
inputs:
  input1:
    type: choice<number>
    options: [0, 1]
  input2:
    type: string
outputs:
  output1:
    value: jobs.job2.outputs.output1
    schema:
      type: number
jobs:
  job1:
    if: inputs.input1 == 0
    outputs:
      output1: parse_int(steps.step2.outputs.args[0])
    steps:
    - id: step1
      uses: ../../target/wasm32-wasip2/debug/output.wasm
      with:
        option1: ${{ inputs.input2 }}
        option2: step1_option2_value
      args: 
        - ${{ inputs.input1.to_string() }}
        - arg2
    - id: step2
      if: steps.step1.outputs.args[0] == "--option1='input2_value'"
      uses: ../../target/wasm32-wasip2/debug/output.wasm
      args: 
        - ${{ steps.step1.outputs.args[2] }}
  job2:
    needs: [job1]
    if: needs.job1.outputs.output1 == 0
    outputs:
      output1: parse_int(steps.step1.outputs.args[0])
    steps:
    - id: step1
      if: 'true'
      uses: ../../target/wasm32-wasip2/debug/output.wasm
      args: 
        - ${{ needs.job1.outputs.output1.to_string() }}
"#;

        use tracing_subscriber::EnvFilter;
        let _ = tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::new("workflows_runner=trace"))
            .try_init();

        let workflow_runner: WorkflowRunner = raw_workflow.parse().unwrap();
        let inputs = serde_json::Map::from_iter(vec![
            ("input1".into(), 0.into()),
            ("input2".into(), "input2_value".into()),
        ]);
        let result = workflow_runner.run(Some(&inputs)).await.unwrap();

        tracing::info!("WorkflowRunResult: {:?}", result);

        assert_eq!(result.to_json(), Some(serde_json::json!({"output1":0})));
    }
}
