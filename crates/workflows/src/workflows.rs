use super::error::WorkflowsResult;
use super::workflow::{Workflow, WorkflowName};
#[cfg(not(feature = "std"))]
use alloc::boxed::Box;
use core::ops::Deref;
use hashbrown::HashMap;

#[derive(Debug, Clone)]
pub struct Workflows(HashMap<WorkflowName, Workflow>);

impl Deref for Workflows {
    type Target = HashMap<WorkflowName, Workflow>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(feature = "serde_yaml")]
impl Workflows {
    #[cfg(feature = "std")]
    pub fn from_file_entries(
        entries: impl Iterator<Item = (impl AsRef<str>, impl AsRef<str>)>,
    ) -> Result<Workflows, Box<dyn core::error::Error>> {
        let mut inner: HashMap<WorkflowName, Workflow> = HashMap::new();
        for (fname, yaml) in entries {
            use core::str::FromStr;
            let workflow = Workflow::from_str(yaml.as_ref())?;
            let workflow_name = workflow
                .name
                .clone()
                .or_else(|| Some(fname.as_ref().into()))
                .unwrap();
            inner.insert(workflow_name, workflow);
        }
        Ok(Workflows(inner))
    }

    #[cfg(feature = "std")]
    fn workflow_name(workflow: &Workflow, path: impl AsRef<std::path::Path>) -> WorkflowName {
        workflow
            .name
            .clone()
            .or_else(|| {
                let file_name = path.as_ref().file_name().unwrap().to_string_lossy();
                Some(file_name.as_ref().into())
            })
            .unwrap()
    }

    #[cfg(feature = "std")]
    pub fn from_dir(
        path: impl AsRef<std::path::Path>,
    ) -> WorkflowsResult<Workflows> {
        let paths = std::fs::read_dir(path)?
            .into_iter()
            .filter_map(|entry| {
                entry.map(|entry| entry.path()).ok().filter(|path| {
                    path.is_file() && path.extension() == Some(std::ffi::OsStr::new("yml"))
                })
            })
            .collect::<Vec<_>>();

        let mut inner: HashMap<WorkflowName, Workflow> = HashMap::new();

        for path in paths {
            let workflow = Workflow::from_path(&path)?;
            let workflow_name = Self::workflow_name(&workflow, &path);
            inner.insert(workflow_name, workflow);
        }

        Ok(Workflows(inner))
    }

    #[cfg(feature = "tokio")]
    pub async fn from_dir_async(
        path: impl AsRef<std::path::Path>,
    ) -> WorkflowsResult<Workflows> {
        let mut entries = tokio::fs::read_dir(path).await?;
        let mut inner: HashMap<WorkflowName, Workflow> = HashMap::new();

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.is_file() && path.extension() == Some(std::ffi::OsStr::new("yml")) {
                let workflow = Workflow::from_path_async(&path).await?;
                let workflow_name = Self::workflow_name(&workflow, &path);
                inner.insert(workflow_name, workflow);
            }
        }

        Ok(Workflows(inner))
    }
}
