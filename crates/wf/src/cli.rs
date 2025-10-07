mod path_or_url;
mod styles;

use clap::{Args, Parser, Subcommand};
pub use path_or_url::PathOrUrl;

#[derive(Args)]
pub struct GlobalOptions {
    /// Sets a custom config file
    #[arg(short, long, value_name = "FILE")]
    pub config: Option<std::path::PathBuf>,

    /// Turn debugging information on
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub debug: u8,

    /// Turn off debugging information
    #[arg(short, long)]
    pub quiet: bool,
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(styles = styles::STYLES)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
    #[clap(flatten)]
    pub global: GlobalOptions,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Run a workflow
    Run {
        /// The workflow to run
        workflow: PathOrUrl,

        /// JSON string of inputs to the workflow
        #[arg(short, long, value_name = "JSON")]
        inputs: Option<String>,
    },
}
