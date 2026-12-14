//! Graph fixtures from Otti M1 (#100 step 11): YAML inputs in
//! `tests/fixtures/graph/`, one JSON snapshot per fixture.
//!
//! The YAML format is documented in `tests/fixtures/README.md`. Synthetic
//! names only.

use std::fmt;
use std::fs;
use std::path::Path;

use otti_api::{Graph, Report, ReporterId, Timestamp, snapshot_hash};
use otti_core::config::Config;
use otti_core::graph::build_graph;
use otti_core::store::{IdentityLink, Inputs, Lease, LeaseFlag, StoredReport};
use serde::Deserialize;
use serde::de::{self, Deserializer, SeqAccess, Visitor};
use uuid::Uuid;

/// One fixture file: inputs to [`build_graph`] at a fixed `now`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    now: Timestamp,
    server_boot: Timestamp,
    #[serde(default)]
    reports: Vec<FixtureReport>,
    #[serde(default)]
    leases: Leases,
    #[serde(default)]
    links: Vec<FixtureLink>,
    #[serde(default)]
    config: Config,
}

/// A stored snapshot and the server time it was accepted.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureReport {
    reporter: ReporterId,
    received_at: Timestamp,
    report: Report,
}

/// Stored leases, or the literal `leases: failed` for a failed lease read.
#[derive(Debug)]
enum Leases {
    Loaded(Vec<FixtureLease>),
    Failed,
}

impl Default for Leases {
    fn default() -> Self {
        Leases::Loaded(Vec::new())
    }
}

impl<'de> Deserialize<'de> for Leases {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LeasesVisitor;

        impl<'de> Visitor<'de> for LeasesVisitor {
            type Value = Leases;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("`failed` or a list of leases")
            }

            fn visit_str<E>(self, value: &str) -> Result<Leases, E>
            where
                E: de::Error,
            {
                if value == "failed" {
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
                while let Some(lease) = seq.next_element::<FixtureLease>()? {
                    leases.push(lease);
                }
                Ok(Leases::Loaded(leases))
            }
        }

        deserializer.deserialize_any(LeasesVisitor)
    }
}

/// A lease row as written in a fixture.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureLease {
    reporter: ReporterId,
    /// Defaults to the nil UUID; fixtures that don't test instance conflicts
    /// omit it.
    #[serde(default)]
    instance_id: Uuid,
    last_seen_at: Timestamp,
    /// Defaults to `last_seen_at`, keeping the clock-skew rule quiet.
    #[serde(default)]
    last_sent_at: Option<Timestamp>,
    #[serde(default)]
    flag: FixtureFlag,
}

/// Lease lifecycle flag in a fixture.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum FixtureFlag {
    #[default]
    None,
    Leaving,
    Conflict,
}

/// A stored VM ↔ host identity decision as written in a fixture.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureLink {
    vm_reporter: ReporterId,
    host_reporter: ReporterId,
    local_id: String,
    /// Defaults to the fixture's `now`.
    #[serde(default)]
    decided_at: Option<Timestamp>,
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
            reports: self
                .reports
                .iter()
                .map(|r| StoredReport {
                    reporter: r.reporter.clone(),
                    hash: snapshot_hash(&r.report),
                    report: r.report.clone(),
                    received_at: r.received_at,
                })
                .collect(),
            leases: match &self.leases {
                Leases::Failed => None,
                Leases::Loaded(leases) => Some(
                    leases
                        .iter()
                        .map(|l| Lease {
                            reporter: l.reporter.clone(),
                            instance_id: l.instance_id,
                            last_seen_at: l.last_seen_at,
                            last_sent_at: l.last_sent_at.unwrap_or(l.last_seen_at),
                            flag: match l.flag {
                                FixtureFlag::None => LeaseFlag::None,
                                FixtureFlag::Leaving => LeaseFlag::Leaving,
                                FixtureFlag::Conflict => LeaseFlag::Conflict,
                            },
                        })
                        .collect(),
                ),
            },
            links: self
                .links
                .iter()
                .map(|l| IdentityLink {
                    vm_reporter: l.vm_reporter.clone(),
                    host_reporter: l.host_reporter.clone(),
                    local_id: l.local_id.clone(),
                    decided_at: l.decided_at.unwrap_or(self.now),
                })
                .collect(),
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
    insta::glob!("fixtures/graph/*.yaml", |path| {
        let fixture = Fixture::load(path);
        let graph = fixture.graph();
        insta::assert_json_snapshot!(graph);
    });
}

#[test]
fn all_fixtures_parse() {
    let mut count = 0;
    for entry in fs::read_dir("tests/fixtures/graph").expect("fixtures directory") {
        let path = entry.expect("fixture entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yaml") {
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
