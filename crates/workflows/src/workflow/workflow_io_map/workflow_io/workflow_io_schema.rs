mod built_in_schema;
mod json_schema_location;

use super::{IsRequired, TryToJsonSchema};
use crate::error::WorkflowsResult;
pub use built_in_schema::BuiltInSchema;
pub use json_schema_location::JsonSchemaLocation;

#[derive(Debug, PartialEq, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(untagged)
)]
pub enum WorkflowIoSchema {
    BuiltIn(BuiltInSchema),
    JsonSchema(JsonSchemaLocation),
}

impl IsRequired for WorkflowIoSchema {
    fn is_required(&self) -> bool {
        match self {
            WorkflowIoSchema::BuiltIn(built_in) => built_in.is_required(),
            WorkflowIoSchema::JsonSchema(_) => true,
        }
    }
}

#[cfg(feature = "jsonschema")]
impl TryToJsonSchema for WorkflowIoSchema {
    fn try_to_json_schema(&self) -> WorkflowsResult<serde_json::Value> {
        match self {
            WorkflowIoSchema::BuiltIn(built_in) => Ok(built_in.to_json_schema()),
            WorkflowIoSchema::JsonSchema(location) => location.get_schema(),
        }
    }

    async fn try_to_json_schema_async(&self) -> WorkflowsResult<serde_json::Value> {
        match self {
            WorkflowIoSchema::BuiltIn(built_in) => Ok(built_in.to_json_schema()),
            WorkflowIoSchema::JsonSchema(location) => location.get_schema_async().await,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn serde() {
        let raw = r#"type: string"#;
        let deserialized: WorkflowIoSchema = serde_yaml::from_str(raw).unwrap();
        assert!(matches!(deserialized, WorkflowIoSchema::BuiltIn(_)));
        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(raw, serialized.trim());

        let raw = r#"https://json-schema.org/draft-07/schema"#;
        let deserialized: WorkflowIoSchema = serde_yaml::from_str(raw).unwrap();
        assert!(matches!(deserialized, WorkflowIoSchema::JsonSchema(_)));
        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(raw, serialized.trim());
    }
}
