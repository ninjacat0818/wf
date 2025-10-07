mod workflow_input;
mod workflow_io_schema;
mod workflow_output;

use crate::error::WorkflowsResult;
pub use workflow_input::WorkflowInput;
pub use workflow_output::WorkflowOutput;

pub trait IsRequired {
    fn is_required(&self) -> bool;
}

pub trait TryToJsonSchema {
    #[cfg(feature = "jsonschema")]
    fn try_to_json_schema(&self) -> WorkflowsResult<serde_json::Value>;
    #[cfg(feature = "jsonschema")]
    fn try_to_json_schema_async(&self) -> impl std::future::Future<Output = WorkflowsResult<serde_json::Value>>;
}
