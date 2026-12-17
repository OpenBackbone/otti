//! Command line of `otti`.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use url::Url;

/// Command line of `otti`.
#[derive(Debug, Parser)]
#[command(version)]
pub struct CommandLine {
    /// Base URL of the Otti server.
    #[arg(long, global = true)]
    pub server: Option<Url>,
    /// Path of the file holding the bearer token.
    #[arg(long, global = true)]
    pub token_file: Option<PathBuf>,
    /// Path of the CLI state directory holding proxy tokens and identities.
    #[arg(long, global = true)]
    pub state_dir: Option<PathBuf>,
    /// Subcommand to run.
    #[command(subcommand)]
    pub command: CommandLineCommand,
}

/// Subcommand selected on the command line.
#[derive(Debug, Subcommand)]
pub enum CommandLineCommand {
    /// Finds nodes by public ID or alias.
    Where(WhereOptions),
    /// Shows the nodes affected when a root fails.
    Impact(ImpactOptions),
    /// Prints the current graph JSON.
    Graph,
    /// Creates a single-use join token.
    JoinToken(JoinTokenOptions),
    /// Enrolls one inventory device as a proxy reporter.
    Enroll(EnrollOptions),
    /// Refreshes proxy reports of enrolled inventory devices.
    Refresh(RefreshOptions),
    /// Checks candidate labels against the stored graph.
    Check(CheckOptions),
}

/// Arguments of the `where` subcommand.
#[derive(Debug, Args)]
pub struct WhereOptions {
    /// Public ID or alias to look up.
    pub query: String,
    /// Prints the API nodes as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of the `impact` subcommand.
#[derive(Debug, Args)]
pub struct ImpactOptions {
    /// Public ID or alias of the root node.
    pub root: String,
    /// Prints the API impact as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Options of the `join-token` subcommand.
#[derive(Debug, Args)]
pub struct JoinTokenOptions {
    /// Lifetime of the join token in seconds; the server default applies when
    /// absent.
    #[arg(long)]
    pub ttl_seconds: Option<u32>,
    /// Prints the API response as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of the `enroll` subcommand.
#[derive(Debug, Args)]
pub struct EnrollOptions {
    /// Inventory device name to enroll.
    pub name: String,
    /// Path of the inventory YAML file.
    #[arg(long)]
    pub inventory: PathBuf,
    /// Prints the enrollment summary as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of the `refresh` subcommand.
#[derive(Debug, Args)]
pub struct RefreshOptions {
    /// Inventory device name to refresh.
    pub name: Option<String>,
    /// Refreshes every inventory device.
    #[arg(long, required_unless_present = "name", conflicts_with = "name")]
    pub all: bool,
    /// Path of the inventory YAML file.
    #[arg(long)]
    pub inventory: PathBuf,
    /// Prints the refresh report as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Options of the `check` subcommand.
#[derive(Debug, Args)]
pub struct CheckOptions {
    /// Public ID of the host the candidate node runs on.
    #[arg(long)]
    pub host: String,
    /// Group of the candidate node, when it has one.
    #[arg(long)]
    pub group: Option<String>,
    /// Path of a flat YAML or JSON map of candidate labels; `-` reads stdin.
    #[arg(long)]
    pub labels: Option<PathBuf>,
    /// Candidate label as `key=value`; may repeat and merges with `--labels`.
    #[arg(long)]
    pub label: Vec<String>,
    /// Prints the API response as JSON.
    #[arg(long)]
    pub json: bool,
}
