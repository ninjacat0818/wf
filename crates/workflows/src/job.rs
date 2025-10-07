mod job_id;
mod job_if;
mod job_name;
mod job_needs;
mod job_outputs;

use super::step::*;
#[cfg(not(feature = "std"))]
use alloc::vec::Vec;
pub use job_id::*;
pub use job_if::*;
pub use job_name::*;
pub use job_needs::*;
pub use job_outputs::*;

pub type Steps = Vec<Step>;

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Job {
    pub outputs: Option<JobOutputs>,
    pub name: Option<JobName>,
    pub needs: Option<JobNeeds>,
    pub r#if: Option<JobIf>,
    pub steps: Steps,
}

#[cfg(feature = "serde_yaml")]
impl TryFrom<&str> for Job {
    type Error = serde_yaml::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        serde_yaml::from_str(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let _ = Job {
            name: Some("Test Job".into()),
            r#if: Some("true".into()),
            needs: Some(vec!["job1", "job2"].into()),
            outputs: Some(vec![("output1", "output1_value"), ("output2", "output2_value")].into()),
            steps: vec![
                Step {
                    id: Some("step1".into()),
                    r#if: Some("true".into()),
                    name: Some("Step 1".into()),
                    uses: Some("target/wasm32-wasip2/debug/hello_world.wasm".into()),
                    ..Default::default()
                },
                Step::default(),
            ],
        };
    }
}
