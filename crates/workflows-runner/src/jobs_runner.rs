mod jobs_run_result;

// internal
use super::error::RunnerResult;
use super::job_runner::{JobRunResult, JobRunner};
use super::workflow_runner::WorkflowRunnerMeta;
pub use jobs_run_result::JobsRunResult;

// crate
use hashbrown::{HashMap, HashSet};
use workflows_rs::{Job, JobId, Jobs};

// std
use std::ops::Deref;
use std::sync::{Arc, Mutex};

// tokio
use tokio::sync::{Mutex as AsyncMutex, Notify, mpsc};
use tokio::task::JoinHandle;

pub struct JobsRunner<'a> {
    jobs: &'a Jobs,
    scope: Arc<Mutex<rhai::Scope<'static>>>,
    meta: Arc<WorkflowRunnerMeta>,
}

impl<'a> JobsRunner<'a> {
    pub fn new(
        jobs: &'a Jobs,
        scope: Arc<Mutex<rhai::Scope<'static>>>,
        meta: Arc<WorkflowRunnerMeta>,
    ) -> Self {
        JobsRunner { jobs, scope, meta }
    }

    fn unwrap_completed(
        completed: Arc<AsyncMutex<HashMap<Arc<JobId>, Arc<JobRunResult>>>>,
    ) -> HashMap<JobId, JobRunResult> {
        Arc::try_unwrap(completed)
            .map(
                |mutex: AsyncMutex<HashMap<Arc<JobId>, Arc<JobRunResult>>>| {
                    mutex
                        .into_inner()
                        .into_iter()
                        .map(|(id, result)| {
                            let id = Arc::try_unwrap(id).unwrap();
                            let result = Arc::try_unwrap(result).unwrap();
                            (id, result)
                        })
                        .collect::<HashMap<_, _>>()
                },
            )
            .unwrap()
    }

    pub async fn run(&self) -> RunnerResult<JobsRunResult> {
        let (tx, mut rx) = mpsc::unbounded_channel();
        let mut completed: Arc<AsyncMutex<HashMap<Arc<JobId>, Arc<JobRunResult>>>> =
            Arc::new(AsyncMutex::new(HashMap::new()));
        let mut unresolved = Arc::new(AsyncMutex::new(HashSet::new()));
        let mut handles = Vec::new();

        let mut guard = unresolved.lock().await;
        for (id, jr) in self.jobs.iter() {
            let id = Arc::new(id.clone());
            if jr.needs.is_none() || jr.needs.as_ref().unwrap().is_empty() {
                tx.send(Some(id)).unwrap();
            } else {
                guard.insert(id);
            }
        }
        drop(guard);

        let needs_map = Arc::new(
            self.jobs
                .iter()
                .map(|(id, job)| (id.clone(), job.needs.clone()))
                .collect::<HashMap<_, _>>(),
        );

        while let Some(id) = rx.recv().await.unwrap() {
            tracing::debug!("Received job to run: {:?}", id);
            let job = self.jobs.get(id.as_ref()).unwrap().to_owned();
            let scope = self.scope.clone();
            let meta = self.meta.clone();
            let needs_map = needs_map.clone();
            let tx = tx.clone();
            let completed: Arc<AsyncMutex<HashMap<Arc<JobId>, Arc<JobRunResult>>>> =
                completed.clone();
            let unresolved = unresolved.clone();

            let handle: JoinHandle<RunnerResult<()>> = tokio::spawn(async move {
                tracing::debug!("Starting job: {:?}", id);

                let scope = Arc::new(Mutex::new(scope.lock().unwrap().clone()));
                if job.needs.is_some() {
                    let completed = completed.lock().await;
                    let mut map = rhai::Map::new();
                    for need in job.needs.as_ref().unwrap().iter() {
                        let need_result = completed.get(need).unwrap();
                        map.insert(need.deref().into(), need_result.as_ref().into());
                    }
                    scope.lock().unwrap().push("needs", map);
                }

                let mut job_runner = JobRunner::new(&job, scope, meta);

                let result = job_runner.run().await;
                // FIXME: handle error properly
                let result = result.map_err(|e| {
                    tracing::error!("Job {:?} failed: {:?}", id, e);
                    tx.send(None).unwrap();
                    e
                })?;
                tracing::debug!("Completed job: {:?} with result: {:?}", id, result);

                let completed = &mut completed.lock().await;
                completed.insert(id, Arc::new(result));

                let unresolved = &mut unresolved.lock().await;

                if !unresolved.is_empty() {
                    let resolved = &mut HashSet::new();
                    for id in unresolved.iter() {
                        let is_resolved = needs_map[id.as_ref()]
                            .as_ref()
                            .unwrap()
                            .iter()
                            .all(|need| completed.contains_key(need));
                        if is_resolved {
                            tx.send(Some(id.clone())).unwrap();
                            resolved.insert(id.clone());
                        }
                    }
                    tracing::debug!("Resolved jobs: {:?}", resolved);
                    unresolved.retain(|id| !resolved.contains(id));
                    if unresolved.is_empty() {
                        tracing::debug!("No more unresolved jobs, sending None");
                        tx.send(None).unwrap();
                    }
                }

                Ok(())
            });

            handles.push(handle);
        }
        rx.close();

        for handle in handles {
            let _ = handle.await?;
        }

        Ok(Self::unwrap_completed(completed).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use workflows_rs::Jobs;

    #[tokio::test]
    async fn test_jobs_runner() {
        let raw_jobs = r#"job1:
  needs: []
  steps:
job2:
  needs: [job1]
  steps:
job3:
  needs: [job1, job2]
  steps:
job4:
  needs: []
  steps:
job5:
  needs: [job2, job3]
  steps:
job6:
  needs: [job2, job3, job4]
  steps:
"#;

        let jobs: Jobs = raw_jobs.try_into().unwrap();
        let scope = Arc::new(std::sync::Mutex::new(rhai::Scope::new()));
        let mut jobs_runner =
            JobsRunner::new(&jobs, scope, Arc::new(WorkflowRunnerMeta::default()));
        let result = jobs_runner.run().await.unwrap();

        println!("{:?}", result);
    }
}
