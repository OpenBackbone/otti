# Reference

How to describe your infrastructure to Otti: the `io.otti.*` labels, node
references, metadata, host discovery, the agentless inventory and the CLI
settings. For the HTTP API see [api.md](api.md); for server and agent
configuration, service units and upgrades see the
[server](../crates/otti-server/README.md) and
[agent](../crates/otti-agent/README.md) READMEs.

## Where nodes come from

| Source | Nodes | Group |
| --- | --- | --- |
| `otti-agent` self node | the host itself (`kind: machine` or `vm`) | — |
| `docker` collector | one node per Compose service, children of the host | Compose project |
| `vmware_fusion` collector | one node per VM, children of the host | — |
| `native_services` in the agent config | one node per service, children of the host | default group |
| `otti enroll` / `otti refresh` with an inventory | agentless devices reported by a proxy (`kind: device` by default) | — |
| `io.otti.route.*` labels | one `route` node per hostname | — |

Public IDs are human names: `host-a`, `host-a/app/web` (host, group, node) or
`app.example.test` (route). A VM that runs its own agent merges with its host's
VM child; the host-side name stays as an alias and the child's metadata,
`startup` edges and labels move to the merged node.

## Labels

Labels are `io.otti.*` keys on Compose services, on the agent's self node and
native services (`labels` in the agent config) and on inventory devices. They
add edges to the graph; Otti never guesses a missing edge.

| Label | Meaning |
| --- | --- |
| `io.otti.depends_on: <ref>[,<ref>...]` | This node depends on each reference. |
| `io.otti.depends_on.<alias>.target: <ref>` | One named dependency. |
| `io.otti.depends_on.<alias>.note: <text>` | Free text shown on that edge. |
| `io.otti.route.<alias>.host: <hostname>` | This node serves `<hostname>`; needs `.via`. |
| `io.otti.route.<alias>.via: <ref>[,<ref>...]` | Intermediaries the route passes through, e.g. a reverse proxy. |
| `io.otti.route.<alias>.note: <text>` | Free text shown on the route. |
| `io.otti.metadata.<key>: <value>` | A metadata string on this node (see below). |

An alias is `[a-z][a-z0-9-]{0,30}`. Compose `depends_on` between services of the
same project becomes `startup` edges automatically; a declared `depends_on` to
the same target replaces it.

```yaml
# compose.yaml (synthetic)
services:
  web:
    image: example/web
    labels:
      io.otti.depends_on.db.target: db
      io.otti.depends_on.db.note: stores sessions
      io.otti.route.public.host: app.example.test
      io.otti.route.public.via: svc:edge-a/proxy/caddy
      io.otti.metadata.designation: synthetic-web
  db:
    image: example/db
```

### References

| Form | Resolves to |
| --- | --- |
| `<name>` | A node in the same group on the same host. |
| `<group>/<name>` | A node in another group on the same host. |
| `svc:<host>/<group>/<name>` | A Compose service on any host. |
| `ext:<host>/<name>` | A node in the default group of a host, e.g. a native service. |
| `host:<host>` | Any node by public ID or alias, regardless of kind, e.g. a host or an agentless device (`host:router-a`). |

A reference that matches nothing raises `ref.dangling`; one that matches several
nodes raises `ref.ambiguous`. Neither adds an edge.

### Rules

| Rule | Raised when | Default |
| --- | --- | --- |
| `label.malformed` | A label key or value breaks the grammar, e.g. a route `.host` without `.via`. | error |
| `label.unknown_key` | An `io.otti.*` key is not in the table above. | warning |
| `label.note_conflict` | Two declarations give different notes for the same target. | warning |
| `ref.malformed` | A reference is not one of the forms above. | error |
| `ref.unknown_kind` | A reference has a prefix other than `svc:`, `ext:` or `host:`. | error |
| `ref.dangling` | A reference matches no node. | error |
| `ref.ambiguous` | A reference matches more than one node. | error |
| `route.duplicate_host` | Two nodes declare the same route hostname. | error |
| `node.duplicate_name` | Two nodes share a public ID. | error |
| `identity.conflict` | A strong host identity matches more than one node. | error |
| `identity.proposed` | Two nodes look like the same machine by MAC address only. | warning |
| `identity.weak` | A host has no machine ID and uses a random persisted identity. | warning |
| `clock.skew` | An agent's clock differs from the server's by more than `core.clock_skew_seconds`. | warning |

Change a rule's severity with `core.severities` in the server config (`error`,
`warning` or `off`). Violations appear in `otti graph` and in the response of
`otti check`.

## Metadata

Nodes carry a `metadata` JSON object. Values you declare are strings, written in
any of these places:

- `metadata` on the agent's self node and on each `native_services` entry;
- `metadata` on each inventory device;
- `io.otti.metadata.<key>` labels on any node.

Keys must not be empty or whitespace-only. Keys starting with `agent.`,
`docker.` or `proxy.` belong to the producers and are ignored when declared.
When a label and a config or inventory entry declare the same key, the label
wins. A node's effective metadata may not exceed `core.max_metadata_bytes`
(default `8192`); a larger report is rejected with `413 metadata_too_large`.

`designation` (what the node is for) and `access_scope` (who may reach it) are
recommended conventions:

```yaml
metadata:
  designation: synthetic-edge
  access_scope: synthetic-internal
```

### Filters

`otti where` and `otti graph` take repeatable `--metadata <key>=<value>` filters;
the API takes `metadata.<key>=<value>` query parameters.

```sh
otti where --metadata designation=synthetic-edge
otti where host-a --metadata access_scope=synthetic-internal
otti graph --metadata designation=synthetic-edge
```

- Values match by exact string equality; several filters combine with AND.
- `otti where` with a name and filters returns nodes that match both.
- A filtered graph keeps matching nodes, edges between them and violations about
  them or about no node, with the same revision as the full graph.
- Empty keys or values and duplicate keys are usage errors (`400
  invalid_request` on the API).

## Agentless devices

Devices that can't run an agent (phones, appliances, small boards) are reported
by the `otti` CLI acting as a proxy. List them in an inventory file
([example](../crates/otti-cli/inventory.example.yaml),
[schema](../crates/otti-cli/inventory.schema.json)):

```yaml
format: 1
devices:
  - name: nas-a
    ttl_seconds: 86400
    transport:
      type: ssh
      destination: admin@nas-a.example.test
  - name: phone-a
    transport:
      type: adb
      target: mdns:adb-synthetic-0001
  - name: switch-a
    mac_address: 02:00:00:aa:bb:03
    ttl_seconds: 900
    transport:
      type: ping
      address: 192.0.2.20
  - name: router-a
    ttl_seconds: 900
    transport:
      type: tcp
      address: 2001:db8::20
      port: 443
```

| Field | Default | Meaning |
| --- | --- | --- |
| `name` | required | Public ID of the device. |
| `kind` | `device` | Node kind. |
| `mac_address` | — | Optional MAC address used only as an identity hint; normalized to `aa:bb:cc:dd:ee:ff` and rejected when invalid, nil, broadcast or multicast. |
| `labels`, `metadata` | `{}` | As for any node. |
| `ttl_seconds` | `86400` | How long a report counts as alive. |
| `transport` | required | `{type: ssh, destination}`, `{type: adb, target}` (`mdns:<instance>` or `host:port`), `{type: ping, address}` or `{type: tcp, address, port}`. |

The ping and TCP transports check reachability only. Their `address` must be an
IPv4 or IPv6 literal; hostnames, empty or whitespace addresses and option-like
strings are rejected. TCP `port` must be between 1 and 65535. Ping and TCP wait
up to 3 seconds for a reply or connection (the ping command is also bounded at
30 seconds; macOS IPv4 uses `-W 3000` and Linux `-W 3`, while macOS IPv6 relies
on the command bound). They read no identity fields from the device: a declared
`mac_address` becomes a weak identity key (`IdentityKey::MacAddress`) on the
reported subject, and without a machine ID or serial the proxy keeps its stable
persisted weak reporter identity.

ADB probes run `adb connect` to the resolved endpoint before reading device
properties, so an `mdns:` target keeps working when the device's port changes
across restarts. Wireless-debugging (`_adb-tls-connect._tcp`) mDNS entries are
preferred; classic (`_adb._tcp`) entries are accepted as a fallback. Pairing
stays a one-time manual step: an unpaired device connects at the TCP level
but refuses property reads.

A failed probe sends no report. A failed enrollment probe calls no API and
stores no collect token; a failed refresh keeps the stored token and sends
nothing; `otti refresh --all` records the failed device and continues with the
others. A device whose last report is older than `ttl_seconds` expires to
`unknown`; a failed check never refreshes its TTL. For devices on a network
fabric that can disappear between checks, use a short TTL such as `900` (five
minutes of refresh interval gives about three refresh intervals before expiry).

Enroll each device once with an admin token, then refresh on a schedule shorter
than its TTL. Refresh uses only the per-device token that enrollment stored and
requires the probed reporter identity to match the identity recorded at
enrollment (or the persisted weak identity for older enrollments). If a device
starts exposing a different machine ID or serial, refresh fails with a reporter
identity change and sends no report; re-enroll the device to bind the new
identity.

```sh
otti enroll nas-a --inventory inventory.yaml
otti refresh --all --inventory inventory.yaml
```

## Host discovery

`otti discover` reads the local host's network tables and prints default
gateways, DNS resolvers and cached neighbours without scanning, changing
anything, or needing a token or server. `--json` prints the same report as JSON.

```sh
otti discover
otti discover --json
```

On macOS it reads `netstat -rn`, `scutil --dns`, `arp -an` and `ndp -an`; on
Linux it reads `ip route show default` (fallback `route -n`), `ip -6 route show
default`, `resolvectl status` (fallback reading `/etc/resolv.conf` with
`cat /etc/resolv.conf`), `ip -4 neigh show` (fallback `arp -an`) and `ip -6
neigh show`. Loopback, `awdl*` and `llw*` interfaces plus permanent, multicast
and broadcast pseudo entries are omitted; a neighbour with an incomplete or
unusable MAC address is still reported with `mac_address: null`. Each failed source adds one warning
and other sources still report; if every source fails, the report with warnings
is still printed and the command exits `1`.

## CLI settings

The `otti` CLI has no implicit server URL or token. Point it at a server
and token file once:

```sh
otti connect http://otti.example.test:8787 --token-file ~/.local/state/otti/write.token
```

`otti connect` verifies the server and token against `/v1/meta` and
`/v1/changes` before writing the config file (mode `0600`), then prints its
path. The config file is `OTTI_CONFIG` or, when unset,
`$XDG_CONFIG_HOME/otti/config.yaml` (otherwise `~/.config/otti/config.yaml`).
It has `format: 1` and optional `server` and `token_file` fields; a relative
`token_file` is resolved against the config file's directory.

Commands that talk to the server resolve the server from flags, then
environment variables, then the config file. Commands that send the CLI token
(`where`, `impact`, `graph`, `check`, `change`, `join-token`, `enroll`) also
resolve the token file the same way; `refresh` uses each enrolled device's
stored collect token instead. Only `join-token` and `enroll` need an
admin-scoped token. The config file is read only when a flag or environment
variable leaves a field unset.

| Flag | Environment | Config file | Default |
| --- | --- | --- | --- |
| `--server` | `OTTI_SERVER` | `server` | — |
| `--token-file` | `OTTI_TOKEN_FILE` | `token_file` | — |
| `--state-dir` | `OTTI_STATE_DIR` | — | `$XDG_STATE_HOME/otti` (otherwise `~/.local/state/otti`); holds proxy tokens of agentless devices |

When the server is missing, or a command that sends the CLI token has no token
file, the command fails with
``no Otti server or token configured; run `otti connect` ``
(exit code `2`). `--json` on `where`, `impact`, `join-token`, `enroll`,
`refresh`, `check`, `discover` and `change` prints JSON output for scripts and
agents. `otti change open` includes the grouped `blast_radius` in both human
and JSON output; check it for the host or network path you depend on before
touching anything.

| Exit code | Meaning |
| --- | --- |
| `0` | Success. |
| `1` | A domain failure: no match, an unknown or ambiguous node, a change that is no longer open, an error-severity violation from `otti check`, or every host discovery source failing. |
| `2` | A usage error, no server or token configured, a bad token, a server error or an unreachable server. |
| `3` | `otti change open` overlaps an open change (`409 change_conflict`). |
