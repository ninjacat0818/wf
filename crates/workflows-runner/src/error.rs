use std::fmt::Display;
use std::ops::Deref;

#[derive(Debug)]
pub enum RunnerError {
    Generic(Box<dyn std::error::Error + Send + Sync>),
    Workflows(workflows_rs::Error),
    Validation(jsonschema::ValidationError<'static>),
    Io(std::io::Error),
    RhaiEvalAltResult(Box<rhai::EvalAltResult>),
    Wasmtime(wasmtime::Error),
    SerdeJson(serde_json::Error),
    TokioJoin(tokio::task::JoinError),
}

pub type RunnerResult<T> = std::result::Result<T, RunnerError>;

impl std::error::Error for RunnerError {}

impl Display for RunnerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunnerError::Generic(err) => write!(f, "Generic error: {}", err),
            RunnerError::Workflows(err) => write!(f, "Workflows error: {}", err),
            RunnerError::Validation(err) => write!(f, "Validation error: {}", err),
            RunnerError::Io(err) => write!(f, "IO error: {}", err),
            RunnerError::RhaiEvalAltResult(err) => write!(f, "Rhai evaluation error: {}", err),
            RunnerError::Wasmtime(err) => write!(f, "Wasmtime error: {}", err),
            RunnerError::SerdeJson(err) => write!(f, "Serde JSON error: {}", err),
            RunnerError::TokioJoin(err) => write!(f, "Tokio join error: {}", err),
        }
    }
}

impl From<&str> for RunnerError {
    fn from(err: &str) -> Self {
        RunnerError::Generic(err.into())
    }
}

impl From<workflows_rs::Error> for RunnerError {
    fn from(err: workflows_rs::Error) -> Self {
        RunnerError::Workflows(err)
    }
}

impl<'i> From<jsonschema::ValidationError<'i>> for RunnerError {
    fn from(err: jsonschema::ValidationError<'i>) -> Self {
        RunnerError::Validation(err.to_owned())
    }
}

impl From<std::io::Error> for RunnerError {
    fn from(err: std::io::Error) -> Self {
        RunnerError::Io(err)
    }
}

impl From<Box<rhai::EvalAltResult>> for RunnerError {
    fn from(err: Box<rhai::EvalAltResult>) -> Self {
        RunnerError::RhaiEvalAltResult(err)
    }
}

impl From<wasmtime::Error> for RunnerError {
    fn from(err: wasmtime::Error) -> Self {
        RunnerError::Wasmtime(err)
    }
}

impl From<serde_json::Error> for RunnerError {
    fn from(err: serde_json::Error) -> Self {
        RunnerError::SerdeJson(err)
    }
}

impl From<tokio::task::JoinError> for RunnerError {
    fn from(err: tokio::task::JoinError) -> Self {
        RunnerError::TokioJoin(err)
    }
}
