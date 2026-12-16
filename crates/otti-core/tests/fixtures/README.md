# Graph fixtures

One YAML file per case in `graph/`, parsed by `tests/fixtures.rs` with
`serde-saphyr` and snapshotted as JSON with `insta`. Names are synthetic only.

Top-level fields (`deny_unknown_fields`, all except `now` and `server_boot`
optional):

| Field | Meaning |
|---|---|
| `now` | Server time passed to `build_graph` (RFC 3339). |
| `server_boot` | Server start time for the boot grace period (RFC 3339). |
| `reports` | Latest stored snapshots, each a full `otti_core::store::StoredReport`: `{ reporter, received_at, hash, report }`. `report` is the wire `otti_api::Report`; `hash` is the stored `compute_snapshot_hash`. |
| `leases` | A list of full `otti_core::store::Lease` values: `{ reporter, instance_id, last_seen_at, last_sent_at, state_flag }` (`state_flag`: `none`, `leaving`, `conflict`), or the literal `failed` for a failed lease read. Omitted means an empty list. |
| `links` | Full `otti_core::store::IdentityLink` values: `{ subject_reporter, host_reporter, child_key, decided_at }`; `child_key` names the matched child in that host's report. |
| `config` | Partial `otti_core::config::Config`; omitted fields use their defaults. |
| `root` | Impact fixtures only (`impact/`): the lookup query passed to `compute_impact`. Graph fixtures omit it and must not set it. |

Every field of a report, lease and link is spelled out; there are no
fixture-side defaults.

Impact fixtures in `impact/` use the same format plus `root`; their
snapshot is the JSON of `compute_impact(&model, root)`, either `Impact` or
`ImpactError`.

Example:

```yaml
now: 2026-12-14T10:01:00Z
server_boot: 2026-12-14T09:00:00Z
reports:
  - reporter: host-a
    received_at: 2026-12-14T10:00:50Z
    hash: 9c2d20f412b3709b4fb9e2fde2024986bdb18ea4a2e28117846151dd09e084f4
    report:
      format: 1
      instance_id: 6f1c2c1e-0000-4000-8000-000000000001
      sequence: 1
      sent_at: 2026-12-14T10:00:50Z
      ttl_seconds: null
      identity_weak: false
      subject:
        key: host-a
        kind: machine
        name: host-a
        group: null
        liveness:
          running: true
          replicas: 1
          running_replicas: 1
        identity_keys: []
        starts_after: []
        labels: {}
        metadata: {}
      children:
        - key: vm:vm-a1
          kind: vm
          name: vm-a1
          group: null
          liveness:
            running: true
            replicas: 1
            running_replicas: 1
          identity_keys: []
          starts_after: []
          labels: {}
          metadata: {}
leases:
  - reporter: host-a
    instance_id: 00000000-0000-4000-8000-000000000001
    last_seen_at: 2026-12-14T10:00:50Z
    last_sent_at: 2026-12-14T10:00:50Z
    state_flag: none
```
