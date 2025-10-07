mod cli;
mod run_workflow;

use clap::Parser;
pub use cli::{Cli, Commands};
pub use run_workflow::run_workflow;

fn init_tracing(options: &cli::GlobalOptions) {
    use tracing::Level;
    use tracing_subscriber::EnvFilter;

    let (wf_level, max_level) = if options.quiet {
        (Level::ERROR, Level::ERROR)
    } else {
        match options.debug {
            0 => (Level::INFO, Level::WARN),
            1 => (Level::DEBUG, Level::INFO),
            2 => (Level::TRACE, Level::DEBUG),
            _ => (Level::TRACE, Level::TRACE),
        }
    };

    let directives =
        format!("wf_rs={wf_level},workflows_rs={wf_level},workflows_runner={wf_level}");

    let _ = tracing_subscriber::fmt()
        .with_max_level(max_level)
        .with_env_filter(EnvFilter::new(directives))
        .try_init();

    tracing::debug!(
        "Tracing initialized. Levels - wf: {}, max: {}",
        wf_level,
        max_level
    );
}

pub async fn main() -> i32 {
    let cli = Cli::parse();

    init_tracing(&cli.global);

    let result = match &cli.command {
        Some(cmd) => match cmd {
            Commands::Run { workflow, inputs } => run_workflow(workflow, inputs).await,
        },
        None => {
            println!("No command provided. Use --help for more information.");
            Ok(())
        }
    };

    if result.is_err() {
        eprintln!("{}", result.unwrap_err());
        std::process::exit(1);
    }

    0
}
