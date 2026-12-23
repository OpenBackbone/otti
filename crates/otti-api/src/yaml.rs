//! YAML serialization and deserialization shared by the server, agent and CLI
//! configuration files.

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Error returned when YAML text does not match a configuration schema.
pub use serde_saphyr::Error as YamlError;
/// Error returned when a configuration value does not serialize to YAML.
pub use serde_saphyr::SerializeError as YamlSerializeError;

/// Parses YAML text into the type of a configuration schema.
pub fn parse_yaml<T: DeserializeOwned>(yaml: &str) -> Result<T, YamlError> {
    serde_saphyr::from_str(yaml)
}

/// Serializes a configuration value to YAML text.
pub fn serialize_yaml<T: Serialize>(_value: &T) -> Result<String, YamlSerializeError> {
    todo!()
}
