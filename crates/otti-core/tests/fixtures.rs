//! Graph fixtures from Otti M1 (#100 step 11): YAML inputs in
//! `tests/fixtures/graph/`, one JSON snapshot per fixture.
//!
//! The YAML format is documented in `tests/fixtures/README.md`. Synthetic
//! names only.

mod common;

use std::fmt;
use std::fs;
use std::path::Path;

use common::constant::*;
use otti_api::{Graph, Timestamp};
use otti_core::config::Config;
use otti_core::graph::build_graph;
use otti_core::store::{IdentityLink, Inputs, Lease, StoredReport};
use serde::Deserialize;
use serde::de::{self, Deserializer, SeqAccess, Visitor};

/// One fixture file: inputs to [`build_graph`] at a fixed `now`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    now: Timestamp,
    server_boot: Timestamp,
    #[serde(default)]
    reports: Vec<StoredReport>,
    #[serde(default)]
    leases: Leases,
    #[serde(default)]
    links: Vec<IdentityLink>,
    #[serde(default)]
    config: Config,
}

/// Stored leases, or the literal `leases: failed` for a failed lease read.
#[derive(Debug)]
enum Leases {
    Loaded(Vec<Lease>),
    Failed,
}

impl Default for Leases {
    fn default() -> Self {
        Leases::Loaded(Vec::new())
    }
}

struct LeasesVisitor;

impl<'de> Visitor<'de> for LeasesVisitor {
    type Value = Leases;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{LEASES_FAILED_KEYWORD}` or a list of leases")
    }

    fn visit_str<E>(self, value: &str) -> Result<Leases, E>
    where
        E: de::Error,
    {
        if value == LEASES_FAILED_KEYWORD {
            Ok(Leases::Failed)
        } else {
            Err(E::invalid_value(de::Unexpected::Str(value), &self))
        }
    }

    fn visit_unit<E>(self) -> Result<Leases, E>
    where
        E: de::Error,
    {
        Ok(Leases::Loaded(Vec::new()))
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Leases, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut leases = Vec::new();
        while let Some(lease) = seq.next_element::<Lease>()? {
            leases.push(lease);
        }
        Ok(Leases::Loaded(leases))
    }
}

impl<'de> Deserialize<'de> for Leases {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(LeasesVisitor)
    }
}

impl Fixture {
    /// Parses a fixture file, panicking with the path on malformed YAML.
    fn load(path: &Path) -> Fixture {
        let text = fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        serde_saphyr::from_str(&text)
            .unwrap_or_else(|e| panic!("invalid fixture {}: {e}", path.display()))
    }

    /// Converts fixture YAML into the store's input contract.
    fn inputs(&self) -> Inputs {
        Inputs {
            reports: self.reports.clone(),
            leases: match &self.leases {
                Leases::Failed => None,
                Leases::Loaded(leases) => Some(leases.clone()),
            },
            links: self.links.clone(),
        }
    }

    /// Runs [`build_graph`] on the fixture inputs.
    fn graph(&self) -> Graph {
        let inputs = self.inputs();
        build_graph(&inputs, self.now, self.server_boot, &self.config)
    }
}

#[test]
fn graph_fixtures() {
    let pattern = format!(
        "{FIXTURES_DIR}{FIXTURE_PATH_SEPARATOR}{GRAPH_FIXTURES_SUBDIR}{FIXTURE_PATH_SEPARATOR}{FIXTURE_GLOB_PREFIX}{FIXTURE_EXTENSION}"
    );
    insta::glob!(&pattern, |path| {
        let fixture = Fixture::load(path);
        let graph = fixture.graph();
        insta::assert_json_snapshot!(graph);
    });
}

#[test]
fn all_fixtures_parse() {
    let fixtures_dir = Path::new(TESTS_DIR)
        .join(FIXTURES_DIR)
        .join(GRAPH_FIXTURES_SUBDIR);
    let mut count = 0;
    for entry in fs::read_dir(fixtures_dir).expect("fixtures directory") {
        let path = entry.expect("fixture entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some(FIXTURE_EXTENSION) {
            continue;
        }
        let fixture = Fixture::load(&path);
        assert!(
            fixture.now >= fixture.server_boot,
            "{}: now must not precede server_boot",
            path.display()
        );
        count += 1;
    }
    assert!(count > 0, "no graph fixtures found");
}
