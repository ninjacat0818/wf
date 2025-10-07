use super::workflow_io_schema::WorkflowIoSchema;
use super::{IsRequired, TryToJsonSchema};
use crate::error::WorkflowsResult;

#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WorkflowOutput {
    pub value: String,
    pub schema: WorkflowIoSchema,
}

impl IsRequired for WorkflowOutput {
    fn is_required(&self) -> bool {
        self.schema.is_required()
    }
}

impl TryToJsonSchema for WorkflowOutput {
    #[cfg(feature = "jsonschema")]
    fn try_to_json_schema(&self) -> WorkflowsResult<serde_json::Value> {
        self.schema.try_to_json_schema()
    }

    #[cfg(feature = "jsonschema")]
    async fn try_to_json_schema_async(&self) -> WorkflowsResult<serde_json::Value> {
        self.schema.try_to_json_schema_async().await
    }
}
