# otti-server

HTTP server and SQLite store for Otti. It is the only crate that depends on
`otti-core`. See the repository [README](../../README.md) for the overview and
the [setup guide](../../skills/otti/setup.md) for a full walkthrough.

## Configuration

Copy [`config.example.yaml`](config.example.yaml) to `/etc/otti/server.yaml` on
Linux or `/usr/local/etc/otti/server.yaml` on macOS and edit it. Run with:

```sh
otti-server serve --config /etc/otti/server.yaml
```

`--config` is optional: without it, the default configuration is used. The YAML
file requires `format: 1` and rejects unknown fields. The fields and defaults
are:

| Field | Default | Meaning |
| --- | --- | --- |
| `format` | required | Must be `1`; any other value is rejected. |
| `bind_address` | `127.0.0.1:8787` | Socket address to bind. |
| `state_dir` | OS state dir for `otti` | Holds `otti.sqlite` and `admin.token`. |
| `core.heartbeat_ttl_seconds` | `45` | Lease TTL for agent heartbeats. |
| `core.boot_grace_seconds` | `90` | Seconds after server start before agent leases can expire. |
| `core.clock_skew_seconds` | `30` | Maximum heartbeat clock difference before `clock.skew`. |
| `core.max_metadata_bytes` | `8192` | Largest metadata JSON one node may carry. |
| `core.change_lease_seconds` | `3600` | Default coordination change lease; must be at least `1`. |
| `core.max_change_lease_seconds` | `86400` | Largest requested change lease; the default lease must not exceed it. |
| `core.severities` | `{}` | Per-rule severity overrides (`error`, `warning`, `off`). |
| `max_request_body_bytes` | `1048576` | Maximum request body accepted, in bytes (1 MiB). |

Without a `state_dir` in the file, the default comes from the `etcetera` XDG
application strategy for app name `otti`: `$XDG_STATE_HOME/otti` when that
variable is an absolute path, otherwise `~/.local/state/otti` on Linux and
macOS. Service units set an explicit `state_dir: /var/lib/otti` because a
service account's home and XDG state directory are not a predictable place to
keep persistent server state.

On start the server creates `state_dir` if needed, opens
`<state_dir>/otti.sqlite` (WAL mode) and applies embedded schema migrations.
The database and its `-wal` and `-shm` files belong together; stop the server
before copying or replacing them, or use the backup command below.

### Bootstrap admin token

On first `serve`, the server creates `<state_dir>/admin.token` containing a new
admin token with a trailing newline, written atomically and with mode `0600`.
The token ID is recorded in the database so the same token stays in use across
restarts. The file rules are enforced on every start on Unix:

- the path must be a regular file (a symlink is rejected);
- it must be owned by the user running the server;
- its mode must not be wider than `0600` (no group or other bits);
- its token must authenticate as an admin token with no reporter bound to it
  and match the recorded bootstrap admin token ID.

If the file is missing after the database already recorded a bootstrap admin
token, the server refuses to start and reports
`admin token was already created but ... is missing; restore it instead of
regenerating the token`. It never regenerates the token. Restore the original
`admin.token` along with backups. On non-Unix platforms bootstrap token
persistence is unsupported.

Point the CLI at the server and this token with `otti connect <server-url>
--token-file <path-to-admin.token>`; it verifies `/v1/meta` and `/v1/changes`
before writing `~/.config/otti/config.yaml`. The CLI has no implicit server URL
or admin token; later commands resolve them from flags, `OTTI_SERVER` and
`OTTI_TOKEN_FILE`, or that config file.

Use the admin token to create single-use join tokens with `otti join-token` or
`POST /v1/join-tokens` (default lifetime 15 minutes), and to create other scoped
tokens such as `read` tokens for CI. Create operational tokens and keep the
bootstrap admin token private.

### Backup

`otti-server backup` writes a consistent copy of the database with SQLite
`VACUUM INTO`:

```sh
umask 077
otti-server backup <path> --config /etc/otti/server.yaml
```

`--config` is optional like `serve`. The command fails if the database file
does not exist or if `<path>` already exists. The destination's parent
directory must exist and be writable by the user running `otti-server backup`.

## Metadata filtering

`GET /v1/nodes` and `GET /v1/graph` accept repeatable
`metadata.<key>=<value>` query parameters. Query keys and values are
percent-decoded (`+` becomes a space) before matching; the suffix after
`metadata.` is the node metadata key. Every filter must match by exact JSON
string equality, and a non-string metadata value never matches.

- `GET /v1/nodes` accepts an optional `query` parameter and optional metadata
  filters, but requires a non-empty `query`, at least one metadata filter, or
  both. The query lookup and metadata filters intersect. Matching nodes keep
  the API `NodeLookup` shape and the base graph revision as the `ETag`; an
  empty result is `200` with `nodes: []`.
- `GET /v1/graph` without metadata filters returns the full graph. With one or
  more filters it retains matching nodes, edges whose endpoints are both
  retained, and violations whose `node` is retained or `null`. The filtered
  response keeps the base graph `revision` and strong `ETag` (including
  `If-None-Match` `304` handling); no matches is `200` with empty `nodes`,
  `edges` and `violations`.

Both endpoints return `400 invalid_request` for malformed percent-encoding in
a query parameter key or a metadata filter value, invalid UTF-8 in a metadata
filter, an empty metadata key or value, or a duplicate decoded metadata key.
`GET /v1/nodes` also returns `400 invalid_request` for an empty `query` value
or when neither `query` nor a metadata filter is present. Query parameters
whose decoded key does not start with `metadata.` are not metadata filters.

For example, `GET /v1/nodes?query=host-a&metadata.designation=synthetic-edge`
looks up `host-a` and keeps it only when its `designation` is
`synthetic-edge`, and `GET /v1/graph?metadata.access_scope=synthetic-internal`
returns the matching subgraph.

## Service units

The `units/` directory contains the systemd and launchd units. Both run the
server as unprivileged user/group `otti` and point at
`/usr/local/bin/otti-server serve --config <platform server config>`.

Linux (systemd) installs
[`units/otti-server.service`](units/otti-server.service) as
`/etc/systemd/system/otti-server.service`:

```sh
sudo useradd --system --user-group --no-create-home --home-dir /var/lib/otti --shell /usr/sbin/nologin otti
sudo install -d -m 0755 /etc/otti
sudo install -m 0600 config.example.yaml /etc/otti/server.yaml
sudo install -m 0644 units/otti-server.service /etc/systemd/system/otti-server.service
sudo systemctl daemon-reload
sudo systemctl enable --now otti-server
```

The unit uses `User=otti`, `Group=otti`, `StateDirectory=otti` and
`StateDirectoryMode=0700`; systemd creates `/var/lib/otti` owned by `otti` with
mode `0700`. `UMask=0077` keeps created state files private. Keep
`state_dir: /var/lib/otti` in `/etc/otti/server.yaml`. The service restarts on
failure after 5 seconds and stops with `SIGTERM` and a 15-second timeout. The
server logs its listening address to stderr, which goes to journald; view it
with `journalctl -u otti-server -f`.

macOS (launchd) installs
[`units/io.openbackbone.otti-server.plist`](units/io.openbackbone.otti-server.plist)
as `/Library/LaunchDaemons/io.openbackbone.otti-server.plist`; create the
`otti` user/group first if it does not exist. launchd does not create a state
directory: create `/var/lib/otti` owned by `otti` with mode `0700` and keep
`state_dir: /var/lib/otti` in the config.

```sh
sudo install -d -m 0755 /usr/local/etc/otti
sudo install -m 0600 config.example.yaml /usr/local/etc/otti/server.yaml
sudo install -d -o otti -g otti -m 0700 /var/lib/otti
sudo install -m 0644 units/io.openbackbone.otti-server.plist /Library/LaunchDaemons/io.openbackbone.otti-server.plist
sudo launchctl bootstrap system /Library/LaunchDaemons/io.openbackbone.otti-server.plist
```

The plist runs as `UserName=otti`, `GroupName=otti`, with `RunAtLoad` and
`KeepAlive` on unsuccessful exit (`SuccessfulExit=false`), throttle interval
10, exit timeout 15 seconds, and stdout/stderr appended to
`/var/log/otti-server.log`. Stop it with
`sudo launchctl bootout system /Library/LaunchDaemons/io.openbackbone.otti-server.plist`
(or `sudo launchctl unload -w /Library/LaunchDaemons/io.openbackbone.otti-server.plist`
on older macOS releases).

## Upgrade and rollback

Upgrade one version at a time and keep the pre-upgrade backup until the new
binary is verified.

1. Stop the service.
2. Create a backup with permissions restricted by `umask 077`:

   ```sh
   sudo systemctl stop otti-server
   sudo install -d -o otti -g otti -m 0700 /var/backups/otti
   sudo -u otti sh -c 'umask 077; /usr/local/bin/otti-server backup /var/backups/otti/pre-upgrade.sqlite --config /etc/otti/server.yaml'
   ```

   On macOS use `launchctl bootout system ...` to stop and the macOS config path
   `/usr/local/etc/otti/server.yaml`.

3. Install the new `/usr/local/bin/otti-server` binary with mode `0755`, start
   the service, and verify the API responds with the new server version:

   ```sh
   curl -fsS http://127.0.0.1:8787/v1/meta
   ```

   On first start the new binary applies migrations to `otti.sqlite`.

Rollback must start from the pre-upgrade backup; do not point an older binary
at a newer database. An older binary detects that the database schema is ahead
of its migrations and exits `1` with `migration error` and `too high` in its
error output. To roll back:

1. Stop the service.
2. Remove `otti.sqlite`, `otti.sqlite-wal` and `otti.sqlite-shm` from the state
   directory (`/var/lib/otti` on Linux). Do not remove `admin.token`.
3. Copy the pre-upgrade backup to `otti.sqlite`, keeping the server user as
   owner and mode `0600` (for example,
   `sudo install -o otti -g otti -m 0600 /var/backups/otti/pre-upgrade.sqlite /var/lib/otti/otti.sqlite`).
4. Reinstall the old `otti-server` binary and start the service.

Any writes accepted after the backup was taken are lost on rollback.

## Container image

[`packaging/Dockerfile`](../../packaging/Dockerfile) builds the distroless
image `ghcr.io/openbackbone/otti-server` for `linux/amd64` and `linux/arm64`.
It uses `gcr.io/distroless/static-debian12:nonroot` and runs as UID/GID `65532`.
The baked `/etc/otti/server.yaml` from
[`packaging/server.container.yaml`](../../packaging/server.container.yaml) is:

```yaml
format: 1
bind_address: 0.0.0.0:8787
state_dir: /var/lib/otti
```

`/var/lib/otti` is declared as a volume and is owned by `65532:65532`. Run it
with a persistent volume:

```sh
docker volume create otti-server-state
docker run -d --name otti-server \
  -p 127.0.0.1:8787:8787 \
  -v otti-server-state:/var/lib/otti \
  ghcr.io/openbackbone/otti-server:0.2.1
```

The container has no shell; `admin.token` is written at `/var/lib/otti/admin.token`
mode `0600` owned by `65532`. Mount a host directory at `/var/lib/otti` (owned
by `65532` and writable) if you need direct access to the token file. To use a
different config, bind-mount it read-only over `/etc/otti/server.yaml`; the
entrypoint runs `/usr/local/bin/otti-server serve --config /etc/otti/server.yaml`.
Images are tagged with the release version (for example `:0.2.1`) and, for
non-prerelease versions, `latest`.
