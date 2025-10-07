use super::cli::PathOrUrl;
use workflows_runner::{WorkflowRunner, parse_raw_inputs};

pub async fn run_workflow(
    workflow: &PathOrUrl,
    raw_inputs: &Option<String>,
) -> Result<(), workflows_runner::Error> {
    let workflow_runner: WorkflowRunner = workflow.to_string().parse()?;
    let inputs = raw_inputs.as_deref().map(parse_raw_inputs).transpose()?;
    let _ = workflow_runner.run(inputs.as_ref()).await?;
    Ok(())
}
