//! Command line of `otti`.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use url::Url;

/// Command line of `otti`.
#[derive(Debug, Parser)]
#[command(version)]
pub struct CommandLine {
    /// Base URL of the Otti server.
    #[arg(long, global = true, value_parser = otti_api::parse_server_url)]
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
    Graph(GraphOptions),
    /// Creates a single-use join token.
    JoinToken(JoinTokenOptions),
    /// Enrolls one inventory device as a proxy reporter.
    Enroll(EnrollOptions),
    /// Refreshes proxy reports of enrolled inventory devices.
    Refresh(RefreshOptions),
    /// Checks candidate labels against the stored graph.
    Check(CheckOptions),
    /// Manages coordination changes over node blast radii.
    Change(ChangeOptions),
    /// Reports default gateways, DNS resolvers and cached neighbours.
    Discover(DiscoverOptions),
    /// Connects to an Otti server and stores the CLI configuration.
    Connect(ConnectOptions),
}

/// Options of the `discover` subcommand.
#[derive(Debug, Args)]
pub struct DiscoverOptions {
    /// Prints the discovery report as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of the `connect` subcommand.
#[derive(Debug, Args)]
pub struct ConnectOptions {
    /// Base URL of the Otti server.
    #[arg(value_parser = otti_api::parse_server_url)]
    pub url: Url,
}

/// Arguments of the `where` subcommand.
#[derive(Debug, Args)]
pub struct WhereOptions {
    /// Public ID or alias to look up; optional when `--metadata` is present.
    #[arg(required_unless_present = "metadata")]
    pub query: Option<String>,
    /// Metadata filter as `<key>=<value>`; may repeat and combines with the
    /// query.
    #[arg(long)]
    pub metadata: Vec<String>,
    /// Prints the API nodes as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Options of the `graph` subcommand.
#[derive(Debug, Args)]
pub struct GraphOptions {
    /// Metadata filter as `<key>=<value>`; may repeat.
    #[arg(long)]
    pub metadata: Vec<String>,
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

/// Arguments of the `change` subcommand.
#[derive(Debug, Args)]
pub struct ChangeOptions {
    /// Operation to perform on coordination changes.
    #[command(subcommand)]
    pub action: ChangeCommand,
}

/// Operation selected for the `change` subcommand.
#[derive(Debug, Subcommand)]
pub enum ChangeCommand {
    /// Opens a coordination change over the touched nodes.
    Open(ChangeOpenOptions),
    /// Lists effective-open coordination changes.
    List(ChangeListOptions),
    /// Shows one coordination change.
    Show(ChangeShowOptions),
    /// Renews a coordination change's lease.
    Renew(ChangeRenewOptions),
    /// Closes a coordination change.
    Close(ChangeCloseOptions),
    /// Abandons a coordination change.
    Abandon(ChangeAbandonOptions),
}

/// Options of the `change open` subcommand.
#[derive(Debug, Args)]
pub struct ChangeOpenOptions {
    /// What the change intends to do.
    #[arg(long)]
    pub intent: String,
    /// Who is making the change.
    #[arg(long)]
    pub actor: String,
    /// Public ID, alias or internal node ID the change touches; may repeat.
    #[arg(long, required = true)]
    pub touch: Vec<String>,
    /// Lease length in seconds; the server default applies when absent.
    #[arg(long)]
    pub lease_seconds: Option<u32>,
    /// Reason for overriding overlapping open changes.
    #[arg(long)]
    pub override_reason: Option<String>,
    /// Prints the change as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Options of the `change list` subcommand.
#[derive(Debug, Args)]
pub struct ChangeListOptions {
    /// Prints the changes as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of the `change show` subcommand.
#[derive(Debug, Args)]
pub struct ChangeShowOptions {
    /// Change ID to show.
    pub id: String,
    /// Prints the change as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of the `change renew` subcommand.
#[derive(Debug, Args)]
pub struct ChangeRenewOptions {
    /// Change ID to renew.
    pub id: String,
    /// New lease length in seconds; the stored lease applies when absent.
    #[arg(long)]
    pub lease_seconds: Option<u32>,
    /// Prints the renewed change as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of the `change close` subcommand.
#[derive(Debug, Args)]
pub struct ChangeCloseOptions {
    /// Change ID to close.
    pub id: String,
    /// Prints the closed change as JSON.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of the `change abandon` subcommand.
#[derive(Debug, Args)]
pub struct ChangeAbandonOptions {
    /// Change ID to abandon.
    pub id: String,
    /// Prints the abandoned change as JSON.
    #[arg(long)]
    pub json: bool,
}
