use super::workflow_io_schema::WorkflowIoSchema;
use super::{IsRequired, TryToJsonSchema};
use crate::error::WorkflowsResult;
use core::ops::Deref;

#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct WorkflowInput(WorkflowIoSchema);

impl IsRequired for WorkflowInput {
    fn is_required(&self) -> bool {
        self.0.is_required()
    }
}

impl TryToJsonSchema for WorkflowInput {
    #[cfg(feature = "jsonschema")]
    fn try_to_json_schema(&self) -> WorkflowsResult<serde_json::Value> {
        self.0.try_to_json_schema()
    }

    #[cfg(feature = "jsonschema")]
    async fn try_to_json_schema_async(&self) -> WorkflowsResult<serde_json::Value> {
        self.0.try_to_json_schema_async().await
    }
}

impl Deref for WorkflowInput {
    type Target = WorkflowIoSchema;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
