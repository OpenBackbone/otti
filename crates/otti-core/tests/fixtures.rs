//! Graph and impact fixtures: YAML inputs in `tests/fixtures/graph/` and
//! `tests/fixtures/impact/`, one JSON snapshot per fixture; the format is
//! documented in `tests/fixtures/README.md`.

mod common;

use std::fmt;
use std::fs;
use std::path::Path;

use common::constant::*;
use otti_api::{Graph, Timestamp};
use otti_core::config::Config;
use otti_core::graph::{build_graph, build_model};
use otti_core::model::Model;
use otti_core::query::compute_impact;
use otti_core::store::{IdentityLink, Inputs, Lease, StoredReport};
use serde::Deserialize;
use serde::de::{self, Deserializer, SeqAccess, Visitor};

/// One fixture file: inputs to [`build_graph`] at a fixed `now`, plus an
/// optional impact root query.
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
    #[serde(default)]
    root: Option<String>,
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
            return Ok(Leases::Failed);
        }
        Err(E::invalid_value(de::Unexpected::Str(value), &self))
    }

    fn visit_unit<E>(self) -> Result<Leases, E>
    where
        E: de::Error,
    {
        Ok(Leases::Loaded(Vec::new()))
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Leases, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut leases = Vec::new();
        while let Some(lease) = sequence.next_element::<Lease>()? {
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
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        serde_saphyr::from_str(&text)
            .unwrap_or_else(|error| panic!("invalid fixture {}: {error}", path.display()))
    }

    /// Converts fixture YAML into the store's input contract.
    fn build_inputs(&self) -> Inputs {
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
    fn build_graph(&self) -> Graph {
        let inputs = self.build_inputs();
        build_graph(&inputs, self.now, self.server_boot, &self.config)
    }

    /// Runs [`build_model`] on the fixture inputs.
    fn build_model(&self) -> Model {
        let inputs = self.build_inputs();
        build_model(&inputs, self.now, self.server_boot, &self.config)
    }
}

/// Parses every fixture in `fixtures_dir` and returns how many it saw.
///
/// Checks fixture invariants, including that `root` is present exactly when
/// `expect_root` is true.
fn parse_all(fixtures_dir: &str, expect_root: bool) -> usize {
    let mut count = 0;
    for entry in fs::read_dir(fixtures_dir).expect("fixtures directory") {
        let path = entry.expect("fixture entry").path();
        if path.extension().and_then(|extension| extension.to_str()) != Some(FIXTURE_EXTENSION) {
            continue;
        }
        let fixture = Fixture::load(&path);
        assert!(
            fixture.now >= fixture.server_boot,
            "{}: now must not precede server_boot",
            path.display()
        );
        assert_eq!(
            fixture.root.is_some(),
            expect_root,
            "{}: root field presence",
            path.display()
        );
        count += 1;
    }
    count
}

#[test]
fn graph_fixtures() {
    insta::glob!(GRAPH_FIXTURES_GLOB, |path| {
        let fixture = Fixture::load(path);
        let graph = fixture.build_graph();
        insta::assert_json_snapshot!(graph);
    });
}

#[test]
fn impact_fixtures() {
    insta::glob!(IMPACT_FIXTURES_GLOB, |path| {
        let fixture = Fixture::load(path);
        let root = fixture.root.as_deref().expect("impact fixture has a root");
        let model = fixture.build_model();
        let outcome = compute_impact(&model, root);
        insta::assert_json_snapshot!(outcome);
    });
}

#[test]
fn all_fixtures_parse() {
    let graph_count = parse_all(GRAPH_FIXTURES_DIR, false);
    let impact_count = parse_all(IMPACT_FIXTURES_DIR, true);
    assert!(graph_count > 0, "no graph fixtures found");
    assert!(impact_count > 0, "no impact fixtures found");
}
