//! YAML serialization and deserialization shared by the server, agent and CLI
//! configuration files.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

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

/// Parses versioned configuration YAML, reporting a `format` other than
/// `expected_format` as `UnsupportedFormat` even when the rest of the schema
/// has changed.
pub fn parse_versioned_yaml<T: DeserializeOwned>(
    yaml: &str,
    expected_format: u32,
) -> Result<T, YamlConfigError> {
    let header: YamlFormatHeader = parse_yaml(yaml).map_err(YamlConfigError::Parse)?;
    if header.format != expected_format {
        return Err(YamlConfigError::UnsupportedFormat {
            got: header.format,
            expected: expected_format,
        });
    }
    parse_yaml(yaml).map_err(YamlConfigError::Parse)
}

/// Serializes a configuration value to YAML text.
pub fn serialize_yaml<T: Serialize>(value: &T) -> Result<String, YamlSerializeError> {
    serde_saphyr::to_string(value)
}

/// Lenient header of a versioned YAML configuration file.
#[derive(Deserialize)]
struct YamlFormatHeader {
    /// Format version declared by the file.
    format: u32,
}
