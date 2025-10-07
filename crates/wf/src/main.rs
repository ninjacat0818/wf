#[tokio::main]
async fn main() {
    let code = wf_rs::main().await;
    std::process::exit(code);
}
