use super::super::jobs_runner::JobsRunResult;
use std::ops::Deref;
use workflows_rs::WorkflowOutputs;

#[derive(Debug, Default)]
pub struct WorkflowRunResult {
    pub outputs: Option<rhai::Map>,
}

impl WorkflowRunResult {
    pub fn new(outputs: Option<rhai::Map>) -> Self {
        WorkflowRunResult { outputs }
    }

    pub fn to_json(&self) -> Option<serde_json::Value> {
        self.as_ref()
            .map(|map| serde_json::to_value(map).unwrap_or_default())
    }
}

impl Deref for WorkflowRunResult {
    type Target = Option<rhai::Map>;

    fn deref(&self) -> &Self::Target {
        &self.outputs
    }
}
