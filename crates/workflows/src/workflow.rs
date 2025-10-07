mod workflow_io_map;
mod workflow_name;
mod workflow_on;

use super::error::WorkflowsResult;
use super::jobs::*;
pub use workflow_io_map::{WorkflowInputs, WorkflowOutputs};
pub use workflow_name::*;
pub use workflow_on::*;

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Workflow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<WorkflowName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inputs: Option<WorkflowInputs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outputs: Option<WorkflowOutputs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<WorkflowOn>,
    pub jobs: Jobs,
    // pub gets : Option<Gets>, // Future work, computed variables may be defined here
}

#[cfg(feature = "jsonschema")]
impl Workflow {
    pub fn inputs_validator(&self) -> Option<WorkflowsResult<jsonschema::Validator>> {
        self.inputs.as_ref().map(|i| i.validator())
    }

    pub async fn inputs_validator_async(&self) -> Option<WorkflowsResult<jsonschema::Validator>> {
        match &self.inputs {
            Some(inputs) => Some(inputs.validator_async().await),
            None => None,
        }
    }

    pub fn outputs_validator(&self) -> Option<WorkflowsResult<jsonschema::Validator>> {
        self.outputs.as_ref().map(|o| o.validator())
    }

    pub async fn outputs_validator_async(&self) -> Option<WorkflowsResult<jsonschema::Validator>> {
        match &self.outputs {
            Some(outputs) => Some(outputs.validator_async().await),
            None => None,
        }
    }
}

#[cfg(feature = "serde_yaml")]
impl core::str::FromStr for Workflow {
    type Err = serde_yaml::Error;

    fn from_str(yaml: &str) -> Result<Self, Self::Err> {
        serde_yaml::from_str(yaml)
    }
}

#[cfg(feature = "serde_yaml")]
impl Workflow {
    #[cfg(feature = "std")]
    pub fn from_reader(file: impl std::io::Read) -> Result<Workflow, serde_yaml::Error> {
        serde_yaml::from_reader(file)
    }

    #[cfg(feature = "std")]
    pub fn from_path(path: impl AsRef<std::path::Path>) -> WorkflowsResult<Workflow> {
        use std::{fs::File, io::BufReader};
        let buf_reader = BufReader::new(File::open(path.as_ref())?);
        Ok(serde_yaml::from_reader(buf_reader)?)
    }

    #[cfg(feature = "tokio")]
    pub async fn from_path_async(path: impl AsRef<std::path::Path>) -> WorkflowsResult<Workflow> {
        let contents = tokio::fs::read_to_string(path.as_ref()).await?;
        Ok(serde_yaml::from_str(&contents)?)
    }
}
