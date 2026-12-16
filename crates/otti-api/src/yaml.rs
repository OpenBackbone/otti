//! YAML deserialization shared by the server and agent configuration files.

use serde::de::DeserializeOwned;

/// Error returned when YAML text does not match a configuration schema.
pub use serde_saphyr::Error as YamlError;

/// Parses YAML text into the type of a configuration schema.
pub fn parse_yaml<T: DeserializeOwned>(yaml: &str) -> Result<T, YamlError> {
    serde_saphyr::from_str(yaml)
}
