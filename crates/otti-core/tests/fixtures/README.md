# Graph fixtures

One YAML file per case in `graph/`, parsed by `tests/fixtures.rs` with
`serde-saphyr` and snapshotted as JSON with `insta`. Names are synthetic only.

Top-level fields (`deny_unknown_fields`, all except `now` and `server_boot`
optional):

| Field | Meaning |
|---|---|
| `now` | Server time passed to `build_graph` (RFC 3339). |
| `server_boot` | Server start time for the boot grace period (RFC 3339). |
| `reports` | Latest stored snapshots: `{ reporter, received_at, report }`. `report` is the wire `otti_api::Report`; its `hash` is computed with `snapshot_hash`. |
| `leases` | A list of `{ reporter, last_seen_at, last_sent_at?, instance_id?, flag? }` (`flag`: `none` default, `leaving`, `conflict`), or the literal `failed` for a failed lease read. Omitted means an empty list. |
| `links` | Confirmed identity decisions: `{ vm_reporter, host_reporter, local_id, decided_at? }`; `decided_at` defaults to `now`. |
| `config` | Partial `otti_core::config::Config`; omitted fields use their defaults. |

Example:

```yaml
now: 2026-12-14T10:01:00Z
server_boot: 2026-12-14T09:00:00Z
reports:
  - reporter: host-a
    received_at: 2026-12-14T10:00:50Z
    report:
      format: 1
      instance_id: 6f1c2c1e-0000-4000-8000-000000000001
      seq: 1
      sent_at: 2026-12-14T10:00:50Z
      ttl_s: null
      subject:
        name: host-a
        kind: machine
        identity_weak: false
        system_uuid: null
        macs: []
        labels: {}
        services: []
      children:
        - vm:
            local_id: vm-a1
            name: vm-a1
            running: true
            system_uuid: null
            macs: []
leases:
  - reporter: host-a
    last_seen_at: 2026-12-14T10:00:50Z
```
