use tracing_subscriber::EnvFilter;
use workflows_runner::WorkflowRunner;

#[tokio::main]
async fn main() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new("workflows_rs=debug,workflows_runner=debug"))
        .try_init();

    let workflow_runner =
        WorkflowRunner::from_path("./crates/workflows-runner/examples/workflow.yml").unwrap();

    let inputs = serde_json::Map::from_iter(vec![
        ("input1".into(), 0.into()),
        ("input2".into(), "input2_value".into()),
    ]);

    let result = workflow_runner.run(Some(&inputs)).await.unwrap();
    println!("Workflow result: {:?}", result.to_json());
}
