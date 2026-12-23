# Set up Otti

Goal: one `otti-server`, an `otti-agent` on every host, agentless devices
reported by the CLI, and a scoped token for each agent that uses Otti. Ask the
user before installing anything on a machine, opening a port or storing a
token, and confirm which machine runs the server.

Names and addresses below are synthetic; use the user's.

## 1. Plan with the user

Collect, and write down where the user can see it:

- the server host and how other hosts reach it (LAN address, VPN or a reverse
  proxy with TLS); the server binds `127.0.0.1:8787` by default;
- every host that can run `otti-agent` (Linux or macOS), and what runs on each:
  Docker Compose, VMware Fusion VMs, native services worth listing;
- devices that can't run an agent but are reachable over SSH or ADB;
- which agents or people need `read`, `write` or `admin` tokens.

## 2. Server

Container (Linux, any host with Docker):

```sh
docker volume create otti-server-state
docker run -d --name otti-server --restart unless-stopped \
  -p 127.0.0.1:8787:8787 -v otti-server-state:/var/lib/otti \
  ghcr.io/openbackbone/otti-server:0.2.1
```

Publish on a LAN address (`-p 192.0.2.10:8787:8787`) or behind a TLS proxy only
when the user agrees. The admin token is at `/var/lib/otti/admin.token` inside
the volume; the image has no shell, so mount a host directory owned by UID
`65532` at `/var/lib/otti` to read it.

Binary with a service unit: install `otti-server` from the
[release](https://github.com/OpenBackbone/otti/releases) and follow the
[server README](https://github.com/OpenBackbone/otti/blob/main/crates/otti-server/README.md)
(config, systemd or launchd unit, `state_dir: /var/lib/otti`).

Check it:

```sh
curl -fsS http://127.0.0.1:8787/v1/meta
```

On first start the server writes `<state_dir>/admin.token` (mode `0600`). It
is never regenerated: back it up with the state directory and keep it with the
operator.

## 3. CLI and tokens

The bootstrap `admin.token` is operator-only; don't put it on agent machines.
On the operator's machine, create one scoped token per agent or tool with the
narrowest scope. The CLI has no token command; use the API with the admin token:

```sh
umask 077
install -d -m 0700 ~/.local/state/otti
curl -fsS -H "Authorization: Bearer $(cat ~/.local/state/otti/admin.token)" \
  -H 'Content-Type: application/json' \
  -d '{"scope":"write"}' http://otti.example.test:8787/v1/tokens \
  | python3 -c 'import json,sys; print(json.load(sys.stdin)["token"])' > ~/.local/state/otti/write.token
```

| Holder | Scope |
| --- | --- |
| an agent that changes things | `write` |
| a dashboard, CI or a look-only agent | `read` |
| the operator | the bootstrap `admin` token |

Install `otti` from the release on the machine where the agent works, then
point it at the server with the scoped token file the operator placed there:

```sh
otti connect http://otti.example.test:8787 --token-file ~/.local/state/otti/write.token
```

`otti connect` checks the server and token, writes `~/.config/otti/config.yaml`
(mode `0600`) and prints its path. Subsequent commands read the server and
token from that file; override them with `--server`/`--token-file` or
`OTTI_SERVER`/`OTTI_TOKEN_FILE`; see
[CLI settings](https://github.com/OpenBackbone/otti/blob/main/docs/reference.md#cli-settings)
for the full resolution order.

Add `"ttl_seconds": <n>` for a token that should expire. List tokens with
`GET /v1/tokens` and revoke one with `DELETE /v1/tokens/{id}`. Store each token
file with mode `0600` where its holder reads it, never in a repo.

## 4. Agents

On each host, with the admin token on the operator's machine:

```sh
otti join-token          # single use, valid 15 minutes
```

Install `otti-agent` from the release and write its config (mode `0600`) at
`/etc/otti/agent.yaml` (Linux) or `/usr/local/etc/otti/agent.yaml` (macOS):

```yaml
format: 1
server_url: http://otti.example.test:8787
name: host-a
state_dir: /var/lib/otti-agent
join_token: otti_<id>_<secret>
metadata:
  designation: synthetic-app-host
collectors:
  - type: docker            # if the host runs Docker Compose
native_services:
  - name: dns               # services not in containers, worth seeing in the graph
    metadata:
      designation: synthetic-dns
```

Install the bundled systemd or launchd unit from the
[agent README](https://github.com/OpenBackbone/otti/blob/main/crates/otti-agent/README.md)
and start it. On first start the agent exchanges the join token for
`<state_dir>/collect.token`; then remove `join_token` from the config. A VM
that runs its own agent uses `kind: vm`.

## 5. Agentless devices and the network

Find devices to report without an agent from a LAN host, without scanning. On a
host on the network that runs `otti` (no token or server needed):

```sh
otti discover
otti discover --json
```

`otti discover` reads the host's local routing, DNS and neighbour tables and
changes nothing. Read the default gateways (usually the router), DNS resolvers
and cached neighbours; an entry without a MAC address is still listed with
`mac_address: null`. Neighbours with a MAC address are devices that talked to
the host recently; pick the ones worth tracking (router, switch, NAS, printer,
phone) from this list. Run `otti discover` again when a device is missing; a
sleeping phone appears after it uses the network. No port scan is needed.

Choose a transport per device:

- SSH or ADB when you can reach it that way;
- `ping` for always-on appliances with a stable address (router, switch, NAS);
- `tcp` when ping is blocked but a known TCP port answers (for example 443 or 22).

On a network fabric devices disappear and come back, so keep the ping/TCP TTL
short and refresh more often than the TTL: `ttl_seconds: 900` with a refresh
every five minutes gives about three intervals before a device expires to
`unknown`. Copy `mac_address` from `otti discover` where available so the
device has a stable weak identity hint.

Write an inventory:

```yaml
format: 1
devices:
  - name: nas-a
    transport:
      type: ssh
      destination: admin@nas-a.example.test
  - name: phone-a
    transport:
      type: adb
      target: mdns:adb-synthetic-0001
  - name: router-a
    mac_address: 02:00:00:aa:bb:03
    ttl_seconds: 900
    transport:
      type: ping
      address: 192.0.2.20
  - name: printer-a
    mac_address: 02:00:00:aa:bb:04
    ttl_seconds: 900
    transport:
      type: tcp
      address: 2001:db8::20
      port: 443
```

Enroll each device once with the admin token, then schedule a refresh (cron,
systemd timer or launchd) every five minutes for the 900-second TTL:

```sh
otti enroll nas-a --inventory inventory.yaml
otti enroll router-a --inventory inventory.yaml
otti refresh --all --inventory inventory.yaml
```

Refresh uses the per-device tokens enrollment stored in `--state-dir`; it
doesn't need the admin token.

### Declare network edges

Otti never guesses an edge; declare what depends on what:

- on a host self node, add labels to the agent config above

  ```yaml
  labels:
    io.otti.depends_on: host:router-a
  ```

- on an inventory device, add `labels` to its entry

  ```yaml
  labels:
    io.otti.depends_on: host:router-a
  ```

- on a Compose service, add the same label under the service in `compose.yaml`.

`host:<device-public-id>` resolves any node by public ID or alias regardless
of kind, so `host:router-a` works for an agentless `kind: device` as well as a
host. Read exact public IDs from `otti where` or `otti graph`.

The target device must exist in the graph first (enroll/refresh it). Preview
the edge without writing anything:

```sh
otti check --host host-a --label 'io.otti.depends_on=host:router-a' --json
```

Exit `0` means no errors; fix `ref.dangling` (target missing) or `ref.ambiguous`
before writing the label. After you apply the label and the agent reports or
`otti refresh` runs, verify that `otti graph` shows the edge and
`otti impact router-a` lists the dependent host or service.

## 6. Declare dependencies and routes

Add `io.otti.*` labels so impact knows what depends on what and which public
hostnames go where. See [declarations.md](declarations.md).

## 7. Verify

```sh
otti graph | python3 -c 'import json,sys; g=json.load(sys.stdin); [print(n["public_id"], n["state"]) for n in g["nodes"]]; print(g["violations"])'
otti impact host-a
```

- Every host and its children are `alive`; routes are `unknown` by design.
- `violations` is empty, or each one is explained to the user.
- `impact` of the gateway or proxy lists the services and routes the user
  expects. A missing one means a missing label.

## 8. Keep it running

- Back up the server with `otti-server backup <new-path>` (or stop the
  container and copy the volume), together with `admin.token`.
- Upgrade one release at a time: back up, replace the binary or image tag,
  check `/v1/meta`. Agents upgrade by binary replacement and restart; they keep
  their token. Details are in the server README.
