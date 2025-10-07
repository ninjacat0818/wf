use std::borrow::Cow;
use std::path::Path;
use workflows_rs::Workflows;

pub struct WorkflowsRunner<'a>(Cow<'a, Workflows>);

impl WorkflowsRunner<'_> {
    pub fn dispatch(&self, _event: &str) {}
}

impl<'a> WorkflowsRunner<'a> {
    pub fn new(workflows: &'a Workflows) -> Self {
        WorkflowsRunner(Cow::Borrowed(workflows))
    }

    pub fn from_dir(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        let workflows = Workflows::from_dir(path.as_ref())?;
        Ok(WorkflowsRunner(Cow::Owned(workflows)))
    }

    pub async fn from_dir_async(
        path: impl AsRef<Path>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let workflows = Workflows::from_dir_async(path.as_ref()).await?;
        Ok(WorkflowsRunner(Cow::Owned(workflows)))
    }
}
