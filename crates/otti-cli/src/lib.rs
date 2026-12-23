//! Command-line client of Otti.
//!
//! The CLI talks to the Otti server through the `/v1` JSON API and never
//! depends on `otti-core` or `otti-server`.

pub mod agentless;
pub mod api;
pub mod change;
pub mod check;
pub mod cli;
pub mod command;
pub mod command_runner;
pub mod config;
pub mod connect;
pub mod constant;
pub mod discover;
pub mod error;
pub mod inventory;
mod ip;
pub mod metadata_filter;
pub mod output;
mod private_file;
pub mod probe;
pub mod proxy;

pub use agentless::{
    AgentlessError, EnrollSummary, ProxyApi, RefreshFailure, RefreshReport, RefreshSummary,
    enroll_device, format_enroll_summary, format_refresh_report, refresh_all_devices,
    refresh_device, run_enroll, run_refresh,
};
pub use api::{
    ApiClient, ApiError, ProblemClass, classify_http_error, classify_problem, parse_json_response,
    parse_problem,
};
pub use change::{
    build_change_open_request, build_change_renew_request, format_blast_radius_source,
    format_change, format_change_list, format_change_open_response, run_change,
};
pub use check::{
    format_label_check, get_check_exit_code, load_candidate_labels, parse_label_argument,
    parse_labels_map, run_check,
};
pub use cli::{
    ChangeAbandonOptions, ChangeCloseOptions, ChangeCommand, ChangeListOptions, ChangeOpenOptions,
    ChangeOptions, ChangeRenewOptions, ChangeShowOptions, CheckOptions, CommandLine,
    CommandLineCommand, ConnectOptions, DiscoverOptions, EnrollOptions, GraphOptions,
    ImpactOptions, JoinTokenOptions, RefreshOptions, WhereOptions,
};
pub use command::{run_command_line, run_graph, run_impact, run_join_token, run_where};
pub use command_runner::{
    CommandError, CommandOutput, CommandRunner, ProbeCommand, SystemCommandRunner,
    run_checked_command,
};
pub use config::{
    CliConfig, ConfigError, ConfigFile, TokenError, get_default_config_file_path, load_config_file,
    load_token, resolve_config, resolve_config_with_environment,
    resolve_config_with_environment_and_config_file_path,
};
pub use connect::run_connect;
pub use discover::{
    AddressFamily, DefaultGateway, DiscoverPlatform, DiscoverReport, Neighbour,
    build_discover_commands, discover_host_facts, discover_host_facts_for_platform,
    format_discover_report, parse_default_gateways, parse_dns_resolvers, parse_neighbours,
    resolve_discover_platform, run_discover, run_discover_with_runner,
};
pub use error::{CliError, CommandExitCode};
pub use inventory::{
    Inventory, InventoryDevice, InventoryDeviceFile, InventoryError, InventoryFile,
    TransportConfig, build_inventory_schema, get_inventory_device, is_valid_device_name,
    load_inventory, parse_inventory,
};
pub use metadata_filter::{
    MetadataFilter, build_metadata_query_parameters, parse_metadata_filter, parse_metadata_filters,
};
pub use output::{format_impact, format_join_token, format_node_lookup, format_pretty_json};
pub use probe::{
    AdbProbe, PingProbe, ProbeError, ProbeObservation, SshProbe, TcpProbe,
    build_adb_mdns_services_command, build_adb_probe_command, build_ping_probe_command,
    build_ssh_probe_command, parse_adb_getprop_output, parse_adb_probe_output,
    parse_mac_address_lines, parse_machine_id, parse_product_uuid, parse_serial,
    parse_ssh_probe_output, resolve_adb_mdns_target, validate_adb_target, validate_ping_address,
    validate_ssh_destination, validate_tcp_target,
};
pub use proxy::{
    ProxyReporterIdentity, ProxyState, ProxyStateError, build_proxy_report,
    derive_proxy_reporter_identity, read_private_file,
};
