pub type WorkflowsResult<T> = Result<T, WorkflowsError>;

#[derive(Debug)]
pub enum WorkflowsError {
    #[cfg(feature = "std")]
    Io(std::io::Error),
    #[cfg(feature = "serde_yaml")]
    SerdeYaml(serde_yaml::Error),
    #[cfg(feature = "serde_json")]
    SerdeJson(serde_json::Error),
    #[cfg(feature = "jsonschema")]
    JsonSchema(jsonschema::ValidationError<'static>),
    #[cfg(feature = "reqwest")]
    Reqwest(reqwest::Error),
}

impl std::error::Error for WorkflowsError {}

impl std::fmt::Display for WorkflowsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            #[cfg(feature = "std")]
            WorkflowsError::Io(err) => write!(f, "IO error: {}", err),
            #[cfg(feature = "serde_json")]
            WorkflowsError::SerdeJson(err) => write!(f, "Serde JSON error: {}", err),
            #[cfg(feature = "serde_yaml")]
            WorkflowsError::SerdeYaml(err) => write!(f, "Serde YAML error: {}", err),
            #[cfg(feature = "jsonschema")]
            WorkflowsError::JsonSchema(err) => write!(f, "JSON Schema validation error: {}", err),
            #[cfg(feature = "reqwest")]
            WorkflowsError::Reqwest(err) => write!(f, "Reqwest error: {}", err),
        }
    }
}

#[cfg(feature = "std")]
impl From<std::io::Error> for WorkflowsError {
    fn from(err: std::io::Error) -> Self {
        WorkflowsError::Io(err)
    }
}

#[cfg(feature = "serde_yaml")]
impl From<serde_yaml::Error> for WorkflowsError {
    fn from(err: serde_yaml::Error) -> Self {
        WorkflowsError::SerdeYaml(err)
    }
}

#[cfg(feature = "serde_json")]
impl From<serde_json::Error> for WorkflowsError {
    fn from(err: serde_json::Error) -> Self {
        WorkflowsError::SerdeJson(err)
    }
}

#[cfg(feature = "jsonschema")]
impl From<jsonschema::ValidationError<'static>> for WorkflowsError {
    fn from(err: jsonschema::ValidationError<'static>) -> Self {
        WorkflowsError::JsonSchema(err)
    }
}

#[cfg(feature = "reqwest")]
impl From<reqwest::Error> for WorkflowsError {
    fn from(err: reqwest::Error) -> Self {
        WorkflowsError::Reqwest(err)
    }
}
