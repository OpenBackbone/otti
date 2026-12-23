//! YAML serialization and deserialization shared by the server, agent and CLI
//! configuration files.

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Error returned when YAML text does not match a configuration schema.
pub use serde_saphyr::Error as YamlError;
/// Error returned when a configuration value does not serialize to YAML.
pub use serde_saphyr::SerializeError as YamlSerializeError;

/// Error returned when versioned YAML text does not parse or has an
/// unsupported format version.
#[derive(Debug, thiserror::Error)]
pub enum YamlConfigError {
    /// The YAML text did not match the configuration schema.
    #[error(transparent)]
    Parse(#[from] YamlError),
    /// The YAML text declared a format version this binary does not support.
    #[error("unsupported format {got} (expected {expected})")]
    UnsupportedFormat {
        /// Format version found in the YAML text.
        got: u32,
        /// Format version this binary accepts.
        expected: u32,
    },
}

/// Parses YAML text into the type of a configuration schema.
pub fn parse_yaml<T: DeserializeOwned>(yaml: &str) -> Result<T, YamlError> {
    serde_saphyr::from_str(yaml)
}

/// Parses versioned configuration YAML and checks its format against
/// `expected_format`.
///
/// First parses a lenient private `FormatHeader { format: u32 }` with no
/// `deny_unknown_fields`, checks the version against `expected_format`, then
/// parses the full YAML into `T`.
pub fn parse_versioned_yaml<T: DeserializeOwned>(
    _yaml: &str,
    _expected_format: u32,
) -> Result<T, YamlConfigError> {
    todo!()
}

/// Serializes a configuration value to YAML text.
pub fn serialize_yaml<T: Serialize>(_value: &T) -> Result<String, YamlSerializeError> {
    todo!()
}
