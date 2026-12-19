# otti

Otti is a shared, live map of your infrastructure for people and agents. Look up
the graph, check the blast radius of a failure and coordinate changes before they
overlap. A small `otti-server` stores reports and computes the graph; agents
report their host and children, and clients use the JSON `/v1` API through the
`otti` CLI or their own tooling.

## Overview

- `otti-server` stores node reports, computes the live graph, liveness, impact
  and rule checks, and coordinates changes. It listens on loopback by default
  and stores everything in one SQLite database.
- `otti-agent` reports one host and its observed children (Compose services,
  VMware Fusion VMs and native services) to the server.
- `otti` is the command-line client for graph queries, label checks, join
  tokens, agentless proxy devices and change coordination.
- Agents push reports and heartbeats to the server. The server never reaches out
  to hosts or agents; clients pull data over `/v1`.

## Architecture

```mermaid
flowchart LR
  subgraph Clients[Clients]
    CLI["otti CLI"]
    CI["CI jobs / scripts"]
    UI["Other API clients"]
  end

  subgraph Host[Managed host]
    Agent["otti-agent<br/>reports self + children"]
  end

  subgraph ServerSide[otti-server]
    API["HTTP JSON /v1 API"]
    Logic["graph, rules, impact,<br/>leases and changes"]
    DB[("SQLite<br/>otti.sqlite")]
  end

  Agent -->|"reports, heartbeats, leaving<br/>collect token"| API
  CLI -->|"bearer token"| API
  CI -->|"read-scoped token"| API
  UI -->|"bearer token"| API
  API --> Logic
  Logic --> DB
```

The server owns all computation and state. Agents report their own node and
children and send heartbeats; they never open inbound ports for Otti. Everything
the UI, CLI or CI reads comes from the server over HTTP.

## Quickstart

Prerequisites: Rust `1.100.1` (installed by `rust-toolchain.toml`), a C compiler
(Xcode Command Line Tools on macOS; `build-essential` or a `cc` toolchain on
Linux) for bundled SQLite and `aws-lc-sys`, and Linux or macOS. No OpenSSL
development package is needed.

Build the workspace:

```sh
cargo build --workspace --locked
```

Start a server with defaults. With no `--config`, it binds `127.0.0.1:8787`
and stores state in the OS XDG state directory for `otti`
(`~/.local/state/otti` on Linux and macOS, or `$XDG_STATE_HOME/otti`):

```sh
./target/debug/otti-server serve
```

On first start the server creates the bootstrap admin token file
`~/.local/state/otti/admin.token` with mode `0600`, and logs
`otti-server listening on 127.0.0.1:8787`. Never regenerate or share this file;
back it up with the state directory.

Create a single-use join token. The `otti` CLI reads the same default admin
token file and defaults to `http://127.0.0.1:8787`:

```sh
./target/debug/otti join-token
# otti_<id>_<secret>
```

Write a minimal agent configuration (mode `0600` because it contains the join
token), replacing `<join-token>` with the value above:

```sh
umask 077
cat > /tmp/otti-agent.yaml <<'EOF'
format: 1
server_url: http://127.0.0.1:8787
name: host-a
state_dir: /tmp/otti-agent-state
join_token: <join-token>
EOF
```

Start the agent. On first start it exchanges the join token for a collect token
stored in `/tmp/otti-agent-state/collect.token` with mode `0600`. The join token
is single-use; after enrollment it can be removed from the agent config.

```sh
./target/debug/otti-agent --config /tmp/otti-agent.yaml
```

In another terminal, query and coordinate:

```sh
./target/debug/otti graph
./target/debug/otti where host-a
./target/debug/otti impact host-a

./target/debug/otti change open --intent "upgrade web" --actor operator --touch host-a
./target/debug/otti change list
./target/debug/otti change renew <change-id> --lease-seconds 1800
./target/debug/otti change close <change-id>
```

Use `--json` on `where`, `impact`, `join-token`, `check` and `change` commands
for machine-readable output. `change abandon <change-id>` releases a change
without closing it. For a real deployment, install the binaries and units from
a release and use the configuration paths below.

## Install from release

GitHub Releases provide `tar.xz` archives for each package and target:

- `otti-cli-<target>.tar.xz` (binary `otti`)
- `otti-agent-<target>.tar.xz` (binary `otti-agent`)
- `otti-server-<target>.tar.xz` (binary `otti-server`)

Targets: `aarch64-apple-darwin`, `x86_64-unknown-linux-musl` and
`aarch64-unknown-linux-musl`. Each archive contains a single top-level
directory named after the archive stem (for example
`otti-server-aarch64-apple-darwin/`); inside it are the binary, `README.md` and
`LICENSE`, and the agent and server archives also contain their matching
`config.example.yaml` and `units/` directory. Every archive has a `.sha256`
sidecar; verify it before extracting:

```sh
# Linux
sha256sum -c otti-server-x86_64-unknown-linux-musl.tar.xz.sha256
# macOS
shasum -a 256 -c otti-server-aarch64-apple-darwin.tar.xz.sha256
```

Extract an archive (stripping its top-level directory), then install its binary
into `/usr/local/bin`:

```sh
mkdir -p otti-release
tar --strip-components=1 -xJf otti-server-aarch64-apple-darwin.tar.xz -C otti-release
sudo install -m 0755 otti-release/otti-server /usr/local/bin/otti-server
```

Install `otti` and `otti-agent` the same way. Keep the extracted
`config.example.yaml` and `units/` as references for the service setup below.

Configuration file locations:

| Platform | Server config | Agent config |
| --- | --- | --- |
| Linux | `/etc/otti/server.yaml` | `/etc/otti/agent.yaml` |
| macOS | `/usr/local/etc/otti/server.yaml` | `/usr/local/etc/otti/agent.yaml` |

Binaries live in `/usr/local/bin`.

## Configuration

Both YAML files require `format: 1` and reject unknown fields.

Server configuration is parsed by `otti-server`; the example is
[`crates/otti-server/config.example.yaml`](crates/otti-server/config.example.yaml).
With no `--config`, all defaults apply.

| Field | Default | Meaning |
| --- | --- | --- |
| `format` | required | Must be `1`. |
| `bind_address` | `127.0.0.1:8787` | Address the HTTP server binds to. |
| `state_dir` | OS state dir for `otti` | Holds `otti.sqlite` and `admin.token`; default is `$XDG_STATE_HOME/otti` or `~/.local/state/otti`. |
| `core.heartbeat_ttl_seconds` | `45` | Lease TTL for agent heartbeats. |
| `core.boot_grace_seconds` | `90` | Grace period after server start before agent leases can expire. |
| `core.clock_skew_seconds` | `30` | Maximum heartbeat clock difference before `clock.skew`. |
| `core.max_metadata_bytes` | `8192` | Largest metadata JSON one node may carry. |
| `core.change_lease_seconds` | `3600` | Default coordination change lease. |
| `core.max_change_lease_seconds` | `86400` | Largest requested change lease. |
| `core.severities` | `{}` | Per-rule severity overrides (`error`, `warning`, `off`). |
| `max_request_body_bytes` | `1048576` | Largest accepted HTTP request body (1 MiB). |

`core.change_lease_seconds` must be at least `1` and no larger than
`core.max_change_lease_seconds`.

Agent configuration is documented by
[`crates/otti-agent/config.example.yaml`](crates/otti-agent/config.example.yaml)
and [`crates/otti-agent/config.schema.json`](crates/otti-agent/config.schema.json).

| Field | Default | Meaning |
| --- | --- | --- |
| `format` | required | Must be `1`. |
| `server_url` | required | HTTP or HTTPS base URL of the server, e.g. `https://otti.example.test`. |
| `name` | system host name | Name of the agent's self node. |
| `kind` | `machine` | `machine` or `vm`. |
| `state_dir` | OS state dir for `otti-agent` | Holds `collect.token` and `identity`; default is `$XDG_STATE_HOME/otti-agent` or `~/.local/state/otti-agent`. |
| `join_token` | none | Single-use token for first enrollment. |
| `labels` | `{}` | `io.otti.*` labels on the self node; keys must start with `io.otti.`. |
| `metadata` | `{}` | Declared metadata key/value pairs of the self node; values are strings and keys must not be empty or whitespace-only. |
| `native_services` | `[]` | Services reported as children: `{name, labels, metadata}`; names must be non-empty and unique. |
| `collectors` | `[]` | `{type: docker, socket?}` (default socket `/var/run/docker.sock`) or `{type: vmware_fusion, vmrun_path?}` (default `vmrun` on `PATH`; at most one). |
| `heartbeat_interval_seconds` | `15` | Minimum `1`. |
| `snapshot_interval_seconds` | `300` | Minimum `1`. |

The `otti` CLI resolves settings from flags, then environment variables, then
defaults. Its flags are global (`--server`, `--token-file`, `--state-dir`).

| Flag | Environment | Default |
| --- | --- | --- |
| `--server` | `OTTI_SERVER` | `http://127.0.0.1:8787` |
| `--token-file` | `OTTI_TOKEN_FILE` | `<OS state dir for otti>/admin.token` (`~/.local/state/otti/admin.token`) |
| `--state-dir` | `OTTI_STATE_DIR` | `<OS state dir for otti>`; holds proxy tokens and identities for agentless flows |

The default token file is derived from the OS state directory, not from
`--state-dir`/`OTTI_STATE_DIR`, so set `--token-file` explicitly when those
differ. Token files are read as one trimmed token; whitespace inside the token
is rejected. See [crates/otti-server/README.md](crates/otti-server/README.md)
and [crates/otti-agent/README.md](crates/otti-agent/README.md) for token and
state-directory details.

## Metadata and filters

### Declared node metadata

Nodes carry a `metadata` JSON object. Values declared by an operator are
strings, written in any of these places:

- `metadata` on the agent subject and `metadata` on each `native_services`
  entry in the agent config;
- `metadata` on each `devices` entry in the agentless CLI inventory;
- `io.otti.metadata.<key>` labels on any reported node, including agent and
  native service `labels`, inventory `labels` and Docker Compose labels. The
  label value becomes the metadata string value for `<key>`.

Metadata keys must be non-empty and not whitespace-only; agent config and
inventory files reject empty or whitespace-only keys. An
`io.otti.metadata.` label with an empty or whitespace-only key raises a
`label.malformed` violation. Declared metadata adds no label edges.

Producer metadata owns the reserved prefixes `agent.`, `docker.` and `proxy.`
Declarations under those prefixes are ignored, and producer values win over
declared metadata on a collision. Otherwise declared `io.otti.metadata.<key>`
labels win: when a label and config or inventory metadata declare the same
non-reserved key, the label value overrides the config or inventory value and
any reported metadata with that key. Stored report metadata is raw metadata;
effective metadata, including keys declared by `io.otti.metadata.<key>` labels,
is computed for the `core.max_metadata_bytes` size check when a report is
stored and again when building the graph. A report whose effective metadata
exceeds the limit (default `8192` bytes) is rejected with
`413 metadata_too_large`. When a self-reporting VM merges with its host's VM
child, the merged node is the VM subject and keeps the subject's metadata.

Use `designation` and `access_scope` as conventions for common scheduling and
policy queries, for example in agent config:

```yaml
metadata:
  designation: synthetic-edge
  access_scope: synthetic-internal
```

### Metadata filters

`otti where` and `otti graph` accept repeatable `--metadata <key>=<value>`
filters:

```sh
otti where host-a --metadata designation=synthetic-edge
otti where --metadata designation=synthetic-edge --metadata access_scope=synthetic-internal
otti graph --metadata designation=synthetic-edge
```

Filters match metadata values by exact JSON string equality; non-string JSON
metadata never matches. Multiple filters are combined with AND. `otti where`
combines filters with an optional query by intersecting both results, and
leaves its human-readable output unchanged; use `--json` to print the API
`NodeLookup` including node metadata. With no match, `otti where` exits with a
domain error naming the query, the metadata filters, or both. `otti graph`
returns the matching nodes, edges whose endpoints both match, and violations
that concern a retained node or no node, while keeping the base graph revision
and ETag. If nothing matches, the filtered graph is `200` with empty `nodes`,
`edges` and `violations`.

A filter key and value must not be empty, and duplicate keys are rejected.
Malformed filters fail as usage errors before any API request. On the API,
`GET /v1/nodes` and `GET /v1/graph` take repeatable
`metadata.<key>=<value>` query parameters with the same exact-string AND
semantics; `GET /v1/nodes` requires a non-empty `query`, at least one metadata
filter, or both. Malformed percent-encoding in a query parameter key or metadata
filter value, empty keys or values and duplicate decoded keys return
`400 invalid_request`. See
[crates/otti-server/README.md](crates/otti-server/README.md) for the read
endpoint rules.

## Service units

Copy the example configs to the platform paths above and install the bundled
units. Full unit details are in
[crates/otti-server/README.md](crates/otti-server/README.md) and
[crates/otti-agent/README.md](crates/otti-agent/README.md).

Linux (systemd):

```sh
sudo install -d -m 0755 /etc/otti
sudo install -m 0600 crates/otti-server/config.example.yaml /etc/otti/server.yaml
sudo install -m 0600 crates/otti-agent/config.example.yaml /etc/otti/agent.yaml
sudo useradd --system --user-group --no-create-home --home-dir /var/lib/otti --shell /usr/sbin/nologin otti
sudo install -m 0644 crates/otti-server/units/otti-server.service /etc/systemd/system/otti-server.service
sudo install -m 0644 crates/otti-agent/units/otti-agent.service /etc/systemd/system/otti-agent.service
sudo systemctl daemon-reload
sudo systemctl enable --now otti-server otti-agent
```

The systemd server unit runs as unprivileged user/group `otti` with
`StateDirectory=otti` and `StateDirectoryMode=0700`, which creates
`/var/lib/otti` owned by `otti` with mode `0700`; keep `state_dir: /var/lib/otti`
in the server config. The agent unit runs as `root`. Logs go to journald
(`journalctl -u otti-server -f`, `journalctl -u otti-agent -f`). Both units send
`SIGTERM` on stop for a clean shutdown.

macOS (launchd), after creating the `otti` user/group if it does not exist:

```sh
sudo install -d -m 0755 /usr/local/etc/otti
sudo install -m 0600 crates/otti-server/config.example.yaml /usr/local/etc/otti/server.yaml
sudo install -m 0600 crates/otti-agent/config.example.yaml /usr/local/etc/otti/agent.yaml
sudo install -d -o otti -g otti -m 0700 /var/lib/otti
sudo install -m 0644 crates/otti-server/units/io.openbackbone.otti-server.plist /Library/LaunchDaemons/io.openbackbone.otti-server.plist
sudo install -m 0644 crates/otti-agent/units/io.openbackbone.otti-agent.plist /Library/LaunchDaemons/io.openbackbone.otti-agent.plist
sudo launchctl bootstrap system /Library/LaunchDaemons/io.openbackbone.otti-server.plist
sudo launchctl bootstrap system /Library/LaunchDaemons/io.openbackbone.otti-agent.plist
```

The launchd server unit runs as user/group `otti` and does not create a state
directory: create `/var/lib/otti` owned by `otti` with mode `0700` and set
`state_dir: /var/lib/otti` (as in the example config). The agent unit runs as
`root`. Logs are written to `/var/log/otti-server.log` and
`/var/log/otti-agent.log`. Stop a unit with
`sudo launchctl bootout system /Library/LaunchDaemons/<plist>`.

## Upgrade and rollback

Upgrade the server one version at a time and keep the pre-upgrade backup until
the new version has been verified. The example uses the Linux config path; on
macOS substitute `/usr/local/etc/otti/server.yaml`, `/var/lib/otti` and
`launchctl bootout/bootstrap`.

1. Stop the server and write a consistent SQLite backup with `umask 077` so the
   backup file is not group- or world-readable. The destination must not
   already exist and its directory must be writable by `otti`:

   ```sh
   sudo systemctl stop otti-server
   sudo install -d -o otti -g otti -m 0700 /var/backups/otti
   sudo -u otti sh -c 'umask 077; /usr/local/bin/otti-server backup /var/backups/otti/pre-upgrade.sqlite --config /etc/otti/server.yaml'
   ```

2. Install the new `otti-server` binary over `/usr/local/bin/otti-server` with
   mode `0755` and start the service. A newer binary applies any new schema
   migrations on start.
3. Verify `/v1/meta` returns the expected API and server version:

   ```sh
   curl -fsS http://127.0.0.1:8787/v1/meta
   ```

If you must roll back, restore the pre-upgrade backup; an older binary refuses a
newer database schema and exits `1` with `migration error` and `too high` in its
stderr. Stop the service, remove `otti.sqlite`, `otti.sqlite-wal` and
`otti.sqlite-shm` from the state directory, restore the pre-upgrade backup to
`otti.sqlite` with owner and mode set explicitly
(`sudo install -o otti -g otti -m 0600 /var/backups/otti/pre-upgrade.sqlite /var/lib/otti/otti.sqlite`),
keep `admin.token` in place, reinstall the old binary and start the service. Any
writes accepted after the backup are lost.

Agent upgrades are binary replacement and restart: stop the agent, install the
new `otti-agent`, start it. The state directory keeps the collect token and
identity, so no re-enrollment is needed.

## Container image

`ghcr.io/openbackbone/otti-server` is a multi-arch image for `linux/amd64` and
`linux/arm64`, based on distroless static nonroot and running as UID/GID
`65532`. It bakes a config at `/etc/otti/server.yaml` with
`bind_address: 0.0.0.0:8787` and `state_dir: /var/lib/otti`.
`/var/lib/otti` is a volume holding `otti.sqlite` and `admin.token`:

```sh
docker volume create otti-server-state
docker run -d --name otti-server \
  -p 127.0.0.1:8787:8787 \
  -v otti-server-state:/var/lib/otti \
  ghcr.io/openbackbone/otti-server:0.1.0
```

Mount a host directory at `/var/lib/otti` instead of a named volume if you need
to read `admin.token` directly; the directory must be writable by UID `65532`.
To use another config, bind-mount it over `/etc/otti/server.yaml` (read-only).
Images are tagged with the release version and, for non-prerelease versions,
`latest`.

## Releases and versioning

The workspace version in `Cargo.toml` is `0.1.0` and every crate inherits it.
Releases are cut by pushing a tag `v<version>` that matches the workspace
version, for example `v0.1.0`, from `main`. The generated release workflow
(`.github/workflows/release.yml`, maintained with cargo-dist `0.34.0` as pinned
in `dist-workspace.toml`) builds the archives for the three targets and their
checksums. A release smoke gate runs against the built artifacts before the
GitHub Release is published: it verifies the x86_64 Linux archives and, when a
previous release exists, runs `scripts/upgrade-rollback-test.sh` (backup,
upgrade and rollback) from that release; the first release has no previous
release, so the script is skipped. The script always checks that upgrade
preserves data and tokens and that the backup restores, and when the new
server advances the schema version it also checks that the old binary refuses
the migrated database without modifying it. After the release is
announced, the container image is published to `ghcr.io/openbackbone/otti-server`.

CI checks that the generated workflow is current with `dist generate --check`.
See [CONTRIBUTING.md](CONTRIBUTING.md) for the release process and migration
checklist.

## Security and advisories

- Do not open a public issue for a suspected vulnerability. If private
  vulnerability reporting is enabled for this repository, use the Security tab's
  "Report a vulnerability" flow; otherwise contact the maintainers through a
  private channel.
- Use the latest published release. Security fixes are developed on `main` and
  published in a new patch release when warranted; no separate long-term
  support branch is maintained in this repository.
- A scheduled workflow runs weekly, and can be dispatched manually, to execute
  `cargo deny check advisories` against `deny.toml`. Every RustSec advisory
  fails the check (including unmaintained and yanked crates). Scheduled
  failures are recorded in one open tracking issue, and repeat failures add a
  comment to it; a manual dispatch only fails the run.

## CI extension example

CI can check candidate `io.otti.*` labels from a pull request against the
server's rule engine before the change is merged. See
[docs/ci-extension.md](docs/ci-extension.md) for a complete GitHub Actions
example using `otti check` and the failure behavior when the server is
unreachable.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for prerequisites, build/test/lint
commands, coding style (also in [AGENTS.md](AGENTS.md)), the synthetic-data
rule, pull request review and the migration checklist.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
