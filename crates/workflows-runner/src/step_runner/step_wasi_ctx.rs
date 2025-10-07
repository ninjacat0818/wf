mod preopened;

use crate::error::RunnerResult;
use crate::rhai_runtime;
use preopened::Preopened;
use serde_json::json;
use std::sync::Arc;
use wasmtime_wasi::p2::pipe::{MemoryInputPipe, MemoryOutputPipe};
use workflows_rs::{Args, Env};

/// StepWasiCtx is a abstraction layer for the WASI context used in workflow steps.
/// Currently, it can convert to [`wasmtime_wasi::WasiCtx`].
#[derive(Debug)]
pub struct StepWasiCtx {
    pub cli: StepWasiCliCtx,
    pub preopened: Preopened,
}

impl StepWasiCtx {
    pub fn new(env: Option<Env>, args: Option<Args>) -> std::io::Result<Self> {
        let cli = StepWasiCliCtx::new(env, args);
        Ok(StepWasiCtx {
            cli,
            preopened: Preopened::new()?,
        })
    }

    pub fn to_wasmtime_wasi_ctx(&self) -> wasmtime::Result<wasmtime_wasi::WasiCtx> {
        let wasi_ctx = wasmtime_wasi::WasiCtx::builder()
            .envs(&self.cli.environment)
            .args(&self.cli.arguments)
            .stdin(self.cli.stdin.clone())
            .stdout(self.cli.stdout.clone())
            .stderr(self.cli.stderr.clone())
            .preopened_dir(
                self.preopened.dir.path(),
                self.preopened.dir.path().to_string_lossy(),
                wasmtime_wasi::DirPerms::all(),
                wasmtime_wasi::FilePerms::all(),
            )?
            .env("__OUTPUT", self.preopened.output.path().to_string_lossy())
            .build();

        Ok(wasi_ctx)
    }

    pub async fn outputs(&self) -> RunnerResult<rhai::Map> {
        let mut map = rhai::Map::new();
        let output = tokio::fs::read_to_string(self.preopened.output.path()).await?;
        tracing::debug!("Raw output from step: {}", output);
        for line in output.split('\n') {
            tracing::trace!("Parsing line: {}", line);
            if let Some((key, raw_value)) = line.split_once('=') {
                use serde_json::{Map, Value, from_str};
                let value: Value = vec![("inner".into(), from_str::<Value>(raw_value)?)]
                    .into_iter()
                    .collect::<Map<String, Value>>()
                    .into();
                tracing::trace!("Parsed value from line: {:?}", value);
                let parsed = rhai_runtime::RHAI_ENGINE.parse_json(value.to_string(), false)?;
                map.insert(key.into(), parsed.get("inner").unwrap().to_owned());
            }
        }
        tracing::debug!("Parsed outputs from step: {:?}", map);
        Ok(map)
    }
}

#[derive(Debug)]
pub struct StepWasiCliCtx {
    environment: Vec<(String, String)>,
    arguments: Vec<String>,
    initial_cwd: Option<String>,
    // FIXME: need more abstracted way to handle files
    stdin: MemoryInputPipe,
    stdout: MemoryOutputPipe,
    stderr: MemoryOutputPipe,
}

impl StepWasiCliCtx {
    pub fn new(env: Option<Env>, args: Option<Args>) -> Self {
        StepWasiCliCtx {
            environment: env.map_or(vec![], |e| e.to_vec()),
            arguments: args.map_or(vec![], |a| a.to_vec()),
            ..Default::default()
        }
    }
}

impl StepWasiCliCtx {
    pub fn raw_stdout(&self) -> Vec<u8> {
        self.stdout.contents().to_vec()
    }
    pub fn raw_stdout_string(&self) -> String {
        String::from_utf8_lossy(&self.raw_stdout()).into()
    }
    pub fn raw_stderr(&self) -> Vec<u8> {
        self.stderr.contents().to_vec()
    }
    pub fn raw_stderr_string(&self) -> String {
        String::from_utf8_lossy(&self.raw_stderr()).into()
    }
}

impl Default for StepWasiCliCtx {
    fn default() -> Self {
        StepWasiCliCtx {
            environment: Vec::new(),
            arguments: Vec::new(),
            initial_cwd: None,
            stdin: MemoryInputPipe::new(Vec::new()),
            stdout: MemoryOutputPipe::new(1024),
            stderr: MemoryOutputPipe::new(1024),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;
    use crate::wasi_runtime::ComponentRunner;
    use workflows_rs::{Args, Env};

    #[tokio::test]
    async fn test_output() {
        let step_wasi_ctx = StepWasiCtx::new(
            Some(Env::from(vec![
                ("ENV_KEY1", "env_value1"),
                ("ENV_KEY2", "env_value2"),
            ])),
            Some(Args::from(vec!["arg1", "arg2"])),
        )
        .unwrap();

        let wasi_ctx = step_wasi_ctx.to_wasmtime_wasi_ctx().unwrap();
        let mut component_runner = ComponentRunner::new(wasi_ctx);
        component_runner
            .run_component_from_file("../../target/wasm32-wasip2/debug/output.wasm")
            .await
            .unwrap();
        let outputs = step_wasi_ctx.outputs().await.unwrap();

        let actual = serde_json::to_string(&outputs).unwrap();

        let expected = {
            let raw_expected = json!({
                "args": ["arg1", "arg2"],
                "env": {
                    "ENV_KEY1": "env_value1",
                    "ENV_KEY2": "env_value2"
                }
            });
            let parsed = rhai_runtime::RHAI_ENGINE
                .parse_json(raw_expected.to_string(), false)
                .unwrap();
            serde_json::to_string(&parsed).unwrap()
        };

        assert_eq!(actual, expected);
    }
}
