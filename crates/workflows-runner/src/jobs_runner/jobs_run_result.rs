use super::JobRunResult;
use hashbrown::HashMap;
use std::ops::Deref;
use workflows_rs::JobId;

#[derive(Debug, Default)]
pub struct JobsRunResult(HashMap<JobId, JobRunResult>);

impl From<HashMap<JobId, JobRunResult>> for JobsRunResult {
    fn from(map: HashMap<JobId, JobRunResult>) -> Self {
        JobsRunResult(map)
    }
}

impl Deref for JobsRunResult {
    type Target = HashMap<JobId, JobRunResult>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
