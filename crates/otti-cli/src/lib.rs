//! Command-line client of Otti.
//!
//! The CLI talks to the Otti server through the `/v1` JSON API and never
//! depends on `otti-core` or `otti-server`.

pub mod api;
pub mod check;
pub mod cli;
pub mod command;
pub mod config;
pub mod constant;
pub mod error;
pub mod output;

pub use api::{
    ApiClient, ApiError, ProblemClass, classify_http_error, classify_problem, parse_json_response,
    parse_problem,
};
pub use check::{
    format_label_check, get_check_exit_code, load_candidate_labels, parse_label_argument,
    parse_labels_map, run_check,
};
pub use cli::{
    CheckOptions, CommandLine, CommandLineCommand, ImpactOptions, JoinTokenOptions, WhereOptions,
};
pub use command::{run_command_line, run_graph, run_impact, run_join_token, run_where};
pub use config::{
    CliConfig, ConfigError, TokenError, load_token, resolve_config, resolve_config_with_environment,
};
pub use error::{CliError, CommandExitCode};
pub use output::{format_impact, format_join_token, format_node_lookup, format_pretty_json};
