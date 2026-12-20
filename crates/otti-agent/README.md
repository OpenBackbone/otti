# otti-agent

Agent that reports one host's nodes to an Otti server. See the repository
[README](../../README.md) for the overview and the
[setup guide](../../skills/otti/setup.md) for a full walkthrough.

## Configuration

Copy [`config.example.yaml`](config.example.yaml) to `/etc/otti/agent.yaml` on
Linux or `/usr/local/etc/otti/agent.yaml` on macOS and replace the synthetic
server URL, name and join token. The configuration schema is in
[`config.schema.json`](config.schema.json). Both the file and the agent's config
parser require `format: 1` and reject unknown fields.

```yaml
format: 1
server_url: https://otti.example.test
name: host-a
state_dir: /var/lib/otti-agent
join_token: otti_<id>_<secret>
```

Fields and defaults:

| Field | Default | Meaning |
| --- | --- | --- |
| `format` | required | Must be `1`. |
| `server_url` | required | HTTP or HTTPS base URL of the server. |
| `name` | system host name | Self node name; must not be empty. |
| `kind` | `machine` | `machine` or `vm`. |
| `state_dir` | OS state dir for `otti-agent` | Holds `collect.token` and `identity`; default is `$XDG_STATE_HOME/otti-agent` or `~/.local/state/otti-agent`. |
| `join_token` | none | Single-use join token exchanged on first start. |
| `labels` | `{}` | `io.otti.*` labels of the self node; keys must start with `io.otti.`. |
| `metadata` | `{}` | Declared metadata key/value pairs of the self node; values are strings and keys must not be empty or whitespace-only. |
| `native_services` | `[]` | `{name, labels, metadata}` entries reported as service children; names must be non-empty and unique. |
| `collectors` | `[]` | `{type: docker, socket?}` or `{type: vmware_fusion, vmrun_path?}`; defaults are `/var/run/docker.sock` and `vmrun` on `PATH`, and at most one `vmware_fusion` collector is allowed. |
| `heartbeat_interval_seconds` | `15` | Minimum `1`. |
| `snapshot_interval_seconds` | `300` | Minimum `1`. |

Run the agent with its config file:

```sh
otti-agent --config /etc/otti/agent.yaml
```

On macOS use `/usr/local/etc/otti/agent.yaml`.

## Metadata declarations

`metadata` declares string key/value pairs on the agent's self subject node;
`native_services[].metadata` declares them on each service child. Each value is
reported as a JSON string. Keys must be non-empty and not whitespace-only;
parsing rejects empty or whitespace-only keys with an invalid metadata key
error.

The agent always reports `agent.platform`. Declared metadata under the
reserved producer prefixes `agent.`, `docker.` and `proxy.` is ignored, and
producer values win on collision. `io.otti.metadata.<key>` labels declare
metadata on any reported node, including the agent subject, native services
and Compose containers; their string values become the metadata values. When a
label and config or inventory metadata declare the same non-reserved key, the
label value wins. Effective metadata, including keys declared by labels,
counts toward the server's `core.max_metadata_bytes` limit.

`designation` and `access_scope` are recommended conventions:

```yaml
metadata:
  designation: synthetic-edge
  access_scope: synthetic-internal
native_services:
  - name: backup-agent
    labels:
      io.otti.depends_on: host:host-a
    metadata:
      designation: synthetic-backup
```

## Enrollment

Create a single-use join token with an admin token on the server
(`otti join-token`), put it in the agent config as `join_token`, then start the
agent once. On first start it exchanges the join token for a collect token
stored with mode `0600` in `<state_dir>/collect.token`; later starts reuse that
file. The join token is consumed by the exchange and cannot be reused; after
the collect token exists, remove `join_token` from the agent config.

If no collect token exists and no join token is configured, the agent fails
with a missing collect token error.

## Install

Install the release archive `otti-agent-<target>.tar.xz` for
`aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-musl` or
`aarch64-unknown-linux-musl`. The archive has a top-level directory named after
the archive stem (for example `otti-agent-x86_64-unknown-linux-musl/`)
containing the `otti-agent` binary, `README.md`, `LICENSE`, `config.example.yaml`
and the `units/` directory. Verify the archive's `.sha256` sidecar, extract it
with the top-level directory stripped, and install the binary:

```sh
sha256sum -c otti-agent-x86_64-unknown-linux-musl.tar.xz.sha256
mkdir -p otti-agent-release
tar --strip-components=1 -xJf otti-agent-x86_64-unknown-linux-musl.tar.xz -C otti-agent-release
sudo install -m 0755 otti-agent-release/otti-agent /usr/local/bin/otti-agent
```

On macOS use `shasum -a 256 -c` and the `aarch64-apple-darwin` archive. Install
the config as `/etc/otti/agent.yaml` (Linux) or
`/usr/local/etc/otti/agent.yaml` (macOS) with mode `0600`.

## Service units

The bundled unit for your platform is in this crate's `units/` directory; see
[Service units details](#service-units-details) for installation commands and
behavior. Both units run the agent as root and send `SIGTERM` for a clean
shutdown.

## Service units details

The agent runs as `root` because it reads host identity sources (`/etc/machine-id`,
`/sys/class/dmi/id/product_uuid`, `/sys/class/net` and `ioreg`/`ifconfig` on
macOS), the local Docker socket and VMware Fusion's `vmrun`, and writes its
state under its configured `state_dir`.

- Linux (systemd): [`units/otti-agent.service`](units/otti-agent.service),
  installed as `/etc/systemd/system/otti-agent.service`. It starts after
  `network-online.target` and `docker.service`, restarts on failure after 5
  seconds, stops with `SIGTERM` and a 15-second timeout, and runs:

  ```sh
  otti-agent --config /etc/otti/agent.yaml
  ```

  Install it with:

  ```sh
  sudo install -d -m 0755 /etc/otti
  sudo install -m 0600 config.example.yaml /etc/otti/agent.yaml
  sudo install -m 0644 units/otti-agent.service /etc/systemd/system/otti-agent.service
  sudo systemctl daemon-reload
  sudo systemctl enable --now otti-agent
  ```

  Logs go to journald (`journalctl -u otti-agent -f`).

- macOS (launchd):
  [`units/io.openbackbone.otti-agent.plist`](units/io.openbackbone.otti-agent.plist),
  installed as `/Library/LaunchDaemons/io.openbackbone.otti-agent.plist`. It
  runs as `UserName=root` with `RunAtLoad` and unconditional `KeepAlive`, and
  runs:

  ```sh
  otti-agent --config /usr/local/etc/otti/agent.yaml
  ```

  Install it with:

  ```sh
  sudo install -d -m 0755 /usr/local/etc/otti
  sudo install -m 0600 config.example.yaml /usr/local/etc/otti/agent.yaml
  sudo install -m 0644 units/io.openbackbone.otti-agent.plist /Library/LaunchDaemons/io.openbackbone.otti-agent.plist
  sudo launchctl bootstrap system /Library/LaunchDaemons/io.openbackbone.otti-agent.plist
  ```

  Logs are written to `/var/log/otti-agent.log`. Stop it with
  `sudo launchctl bootout system /Library/LaunchDaemons/io.openbackbone.otti-agent.plist`.
  On older macOS releases that lack `bootstrap`, use
  `sudo launchctl load -w /Library/LaunchDaemons/io.openbackbone.otti-agent.plist`
  instead.

On `SIGTERM` (and `SIGINT`), the agent cancels background collectors and makes a
best-effort `POST /v1/leaving` for its current instance before exiting.

## Permissions and state directories

- Agent config paths: `/etc/otti/agent.yaml` on Linux and
  `/usr/local/etc/otti/agent.yaml` on macOS. Keep the file mode `0600` (owned by
  root, the agent user) because it contains the join token before enrollment.
- `state_dir` defaults to the OS XDG state directory for app name `otti-agent`
  (`$XDG_STATE_HOME/otti-agent`, otherwise `~/.local/state/otti-agent`) and is
  set explicitly to `/var/lib/otti-agent` in the example. The agent creates it
  with mode `0700` and keeps state files private with mode `0600`.
- `<state_dir>/collect.token` holds the collect token with mode `0600`, written
  atomically after the join exchange. `<state_dir>/identity` holds a random
  weak reporter identity with mode `0600` when the host has no strong platform
  identity, and is reused across restarts. The agent runs as root, so the state
  directory and files are owned by root; keep the directory on persistent
  storage and back it up if the host identity may change.
- `otti-agent` reads the local Docker daemon over the Unix socket (default
  `/var/run/docker.sock`) and reads VMware Fusion `.vmx` files and `vmrun` when
  the corresponding collectors are configured. It makes only outbound HTTP(S)
  requests to `server_url`; redirects are not followed so bearer tokens stay on
  the configured origin.

## Upgrade

Stop the service, install the new `otti-agent` binary over
`/usr/local/bin/otti-agent`, then start the service again:

```sh
sudo systemctl stop otti-agent
sudo install -m 0755 otti-agent /usr/local/bin/otti-agent
sudo systemctl start otti-agent
```

On macOS use `launchctl bootout`/`bootstrap` with the plist path. The
configuration format (`format: 1`) is stable and the state directory is kept,
so the collect token and identity persist and no re-enrollment is needed. Each
process start creates a new instance ID and sends a full snapshot before its
regular heartbeat/snapshot loop; the server treats the new instance as the
current one for that reporter. Heartbeats run at
`heartbeat_interval_seconds` with up to ±20% jitter, full snapshots at
`snapshot_interval_seconds`, and a heartbeat reply can request an immediate
full snapshot.
