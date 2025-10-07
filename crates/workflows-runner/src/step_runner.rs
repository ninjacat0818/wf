mod expression_util;
mod step_run_result;
mod step_wasi_ctx;

// internal
use super::error::RunnerResult;
use super::wasi_runtime::ComponentRunner;
use super::workflow_runner::WorkflowRunnerMeta;
use expression_util::get_value_replacer;
pub use step_run_result::StepRunResult;
use step_wasi_ctx::StepWasiCtx;

// crate
use workflows_rs::{Args, Env, Step, Uses};

// std
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug)]
pub struct StepRunner<'a> {
    step: &'a Step,
    scope: Arc<Mutex<rhai::Scope<'static>>>,
    meta: Arc<WorkflowRunnerMeta>,
}

impl<'a> StepRunner<'a> {
    pub fn new(
        step: &'a Step,
        scope: Arc<Mutex<rhai::Scope<'static>>>,
        meta: Arc<WorkflowRunnerMeta>,
    ) -> Self {
        StepRunner { step, scope, meta }
    }

    fn eval_if(&self) -> Result<bool, Box<rhai::EvalAltResult>> {
        let scope = &mut self.scope.lock().unwrap();
        self.r#if
            .as_ref()
            .map_or(Ok(true), |step_if| expression_util::eval_if(step_if, scope))
    }

    fn collect_params(&self) -> RunnerResult<(Option<Env>, Option<Args>)> {
        let scope = &mut self.scope.lock().unwrap();
        let replacer = &mut get_value_replacer(scope);
        Ok(self.env_and_args_replaced(replacer)?)
    }

    pub(crate) async fn resolve_uses(&self) -> RunnerResult<Option<PathBuf>> {
        match &self.uses {
            Some(Uses::Url(_url)) => {
                // Resolve URL
                Ok(None)
            }
            Some(Uses::Path(path)) => match self.meta.workflow_path.as_ref() {
                Some(wf_path) => {
                    let base = wf_path.parent().unwrap_or_else(|| Path::new("/"));
                    let full_path = base.join(path);
                    Ok(Some(full_path.canonicalize()?))
                }
                None => Ok(Some(path.canonicalize()?)),
            },
            None => Ok(None),
        }
    }

    pub async fn run(&self) -> RunnerResult<StepRunResult> {
        if self.eval_if()? == false {
            tracing::info!("Step condition not met, skipping step: {:?}", self.id);
            Ok(StepRunResult::skipped())
        } else if let Some(path) = { self.resolve_uses().await? } {
            tracing::debug!("Resolved uses path: {:?}", path);
            let (env, args) = self.collect_params()?;
            tracing::debug!("Collected args: {:?}, env: {:?}", args, env);

            let step_wasi_ctx = StepWasiCtx::new(env, args)?;
            let wasi_ctx = step_wasi_ctx.to_wasmtime_wasi_ctx()?;
            let mut component_runner = ComponentRunner::new(wasi_ctx);
            component_runner.run_component_from_file(path).await?;
            tracing::debug!("Component run completed for step: {:?}", self.id);

            Ok(StepRunResult::new(
                step_wasi_ctx.outputs().await?,
                step_wasi_ctx.cli.raw_stdout_string(),
                step_wasi_ctx.cli.raw_stderr_string(),
            ))
        } else {
            tracing::warn!("No uses path specified.");
            Ok(StepRunResult::skipped())
        }
    }
}

impl<'a> Deref for StepRunner<'a> {
    type Target = Step;

    fn deref(&self) -> &Self::Target {
        self.step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl<'a> StepRunner<'a> {
        fn new_with_default(step: &'a Step) -> Self {
            StepRunner {
                step,
                scope: Arc::new(Mutex::new(rhai::Scope::new())),
                meta: Arc::new(WorkflowRunnerMeta::default()),
            }
        }
    }

    #[tokio::test]
    async fn resolve_uses() {
        let step = Step {
            uses: Some(Uses::Path("tests/wasm/hello_world.wasm".into())),
            ..Default::default()
        };

        let runner = StepRunner::new_with_default(&step);
        let actual = runner.resolve_uses().await.unwrap();
        let expected = Some(Path::new("tests/wasm/hello_world.wasm").into());

        assert_eq!(actual, expected);
    }

    #[tokio::test]
    async fn hello_world() {
        let step = Step {
            uses: Some(Uses::Path("tests/wasm/hello_world.wasm".into())),
            ..Default::default()
        };
        let step_runner = StepRunner::new_with_default(&step);
        let result = step_runner.run().await.unwrap();
        // assert_eq!(step_runner.raw_stdout_string(), "Hello, world!\n");
        // assert_eq!(step_runner.raw_stderr_string(), "Hello, error world!\n");
    }

    #[tokio::test]
    async fn env_and_args() {
        use workflows_rs::{Args, Env, With};

        let step = Step {
            uses: Some(Uses::Path(
                "../../target/wasm32-wasip2/debug/output.wasm".into(),
            )),
            with: Some(With::from(vec![
                ("long-option-name", "long-option-value"),
                ("s", "short-option-value"),
                ("expression-option", r#"Foo ${{ "Bar" }} ${{ "Ba" + "z" }}"#),
            ])),
            args: Some(Args::from(vec!["arg1", "arg2"])),
            env: Some(Env::from(vec![
                ("ENV_KEY1", "env_value1"),
                ("ENV_KEY2", "env_value2"),
            ])),
            ..Default::default()
        };

        let step_runner = StepRunner::new_with_default(&step);
        step_runner.run().await.unwrap();

        let expected = r#"
ENV_KEY1=env_value1
ENV_KEY2=env_value2
--long-option-name='long-option-value'
-s'short-option-value'
arg1
arg2
"#
        .trim_start();

        // assert_eq!(step_runner.raw_stdout_string(), expected);
    }
}
