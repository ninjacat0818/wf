mod workflow_io;

use crate::error::WorkflowsResult;
use core::ops::Deref;
use indexmap::IndexMap;
use workflow_io::{IsRequired, TryToJsonSchema, WorkflowInput, WorkflowOutput};

#[derive(Debug, PartialEq, Eq, Hash, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WorkflowIoName(String);

impl Deref for WorkflowIoName {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[serde(transparent)]
pub struct WorkflowIoMap<T>(IndexMap<WorkflowIoName, T>)
where
    T: TryToJsonSchema + IsRequired;

impl<T> Deref for WorkflowIoMap<T>
where
    T: TryToJsonSchema + IsRequired,
{
    type Target = IndexMap<WorkflowIoName, T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> TryToJsonSchema for WorkflowIoMap<T>
where
    T: TryToJsonSchema + IsRequired,
{
    #[cfg(feature = "jsonschema")]
    fn try_to_json_schema(&self) -> WorkflowsResult<serde_json::Value> {
        let mut properties = serde_json::Map::new();
        let mut required = Vec::<String>::new();
        for (name, io) in self.iter() {
            properties.insert(name.deref().into(), io.try_to_json_schema()?);
            if io.is_required() {
                required.push(name.deref().into());
            }
        }
        Ok(serde_json::json!({
            "type": "object",
            "properties": properties,
            "required": required,
        }))
    }

    #[cfg(feature = "jsonschema")]
    async fn try_to_json_schema_async(&self) -> WorkflowsResult<serde_json::Value> {
        let mut properties = serde_json::Map::new();
        let mut required = Vec::<String>::new();
        for (name, io) in self.iter() {
            properties.insert(name.deref().into(), io.try_to_json_schema_async().await?);
            if io.is_required() {
                required.push(name.deref().into());
            }
        }
        Ok(serde_json::json!({
            "type": "object",
            "properties": properties,
            "required": required,
        }))
    }
}

#[cfg(feature = "jsonschema")]
impl<T> WorkflowIoMap<T>
where
    T: TryToJsonSchema + IsRequired,
{
    pub fn validator(&self) -> WorkflowsResult<jsonschema::Validator> {
        Ok(jsonschema::validator_for(&self.try_to_json_schema()?)?)
    }

    pub async fn validator_async(&self) -> WorkflowsResult<jsonschema::Validator> {
        Ok(jsonschema::validator_for(
            &self.try_to_json_schema_async().await?,
        )?)
    }
}

pub type WorkflowInputs = WorkflowIoMap<WorkflowInput>;
pub type WorkflowOutputs = WorkflowIoMap<WorkflowOutput>;

impl WorkflowInputs {}
impl WorkflowOutputs {}

#[cfg(test)]
mod tests {
    use super::*;

    static RAW_INPUTS: &str = r#"input1:
  type: string
  description: An input
input2:
  type: choice<string>
  options:
  - option1
  - option2
  description: A choice input
"#;

    static RAW_OUTPUTS: &str = r#"output1:
  value: '"option1"'
  schema:
    type: string
output2:
  value: '"output"'
  schema:
    type: choice<string>
    options:
    - option1
    - option2
"#;

    #[test]
    fn serde() {
        let deserialized: WorkflowInputs = serde_yaml::from_str(RAW_INPUTS).unwrap();
        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(RAW_INPUTS, serialized);

        let deserialized: WorkflowOutputs = serde_yaml::from_str(RAW_OUTPUTS).unwrap();
        let serialized = serde_yaml::to_string(&deserialized).unwrap();
        assert_eq!(RAW_OUTPUTS, serialized);
    }

    #[test]
    #[ignore = "requires network access"]
    fn validator() {
        let workflow_inputs: WorkflowInputs = serde_yaml::from_str(RAW_INPUTS).unwrap();
        let validator = workflow_inputs.validator().unwrap();
        validator
            .validate(&serde_json::json!({
                "input1": "a string",
                "input2": "option1",
            }))
            .unwrap();
    }
}
