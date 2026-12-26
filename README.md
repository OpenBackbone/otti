<p align="center">
  <img src="assets/otti.svg" width="128" height="128" alt="otti">
</p>

<h1 align="center">otti</h1>

<p align="center">The safeguard that lets agents run your small infrastructure without blasting it.</p>

## Why Otti

Agents are good plumbers. Hand them the pipes and they fix the leak while you
spend your time on bigger things. I used to run my homelab by hand: the network
gateway, the proxy, a handful of web apps. Now agents fix the network when it
breaks, and they build and deploy demo apps that I either scrap or grow into
real ones. With the same few hours I get about ten times as much done.

That upside has a downside. An agent sees only the task in front of it. It
doesn't know that the proxy it restarts also carries your partner's photo
backup, or that another agent is already halfway through a gateway upgrade.
Several agents behave like a team of people with no shared calendar. They need
the same things a human team needs: a shared picture of what exists, and the
rule that one person works on the gateway while everyone else stays off it.

Otti is that foundation. It tells every agent:

- **what you have**: a live graph of machines, VMs, containers, services and
  public routes, reported by the hosts themselves;
- **how to reach it**: where each node runs and what it is for;
- **the blast radius**: everything that breaks if a node goes down;
- **who is working where**: changes that reserve a blast radius, so a second
  agent whose work overlaps is told to wait.

Otti takes care of the downside so the agents' upside can shine.

```mermaid
sequenceDiagram
  participant A as Agent A
  participant O as otti-server
  participant B as Agent B
  A->>O: impact gateway
  O-->>A: dns, proxy, app.example.test
  A->>O: change open --touch gateway
  O-->>A: 201 change opened
  B->>O: change open --touch app.example.test
  O-->>B: 409 change_conflict (Agent A's change)
  Note over B: waits, or asks a person
  A->>O: change close
  B->>O: change open --touch app.example.test
  O-->>B: 201 change opened
```

## Let your agent set it up

Install the Otti skill into your agents, then ask one of them to set Otti up for
your machines:

```sh
npx skills add OpenBackbone/otti
```

[`skills/otti`](skills/otti/SKILL.md) teaches an agent to install the server,
enroll hosts and devices with least-privilege tokens, declare dependencies and
routes, and check and reserve the blast radius before every change.

## How it works

```mermaid
flowchart LR
  Agent["otti-agent<br/>on each host"] -->|"reports, heartbeats"| Server
  Proxy["otti CLI<br/>agentless devices"] -->|"reports"| Server
  Server["otti-server<br/>graph, impact, changes<br/>SQLite"]
  Client["agents, CLI, CI"] -->|"/v1 API"| Server
```

- `otti-agent` runs on each host and reports the host and what runs on it:
  Compose services, VMware Fusion VMs and native services you list.
- `otti` is the CLI for people and agents. It also reports devices that can't
  run an agent (phones, appliances) over SSH or ADB.
- `otti-server` builds the graph, computes impact and coordinates changes. It
  never connects to your hosts; everything is pushed to it.
- Dependencies and routes come from `io.otti.*` labels next to the code that
  creates them. Otti never guesses an edge.

## Install

Releases ship `otti`, `otti-agent` and `otti-server` for
`aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-musl` and
`aarch64-unknown-linux-musl`, each with a `.sha256` file. Download them from
[GitHub Releases](https://github.com/OpenBackbone/otti/releases):

```sh
curl -LO https://github.com/OpenBackbone/otti/releases/download/v0.4.1/otti-cli-x86_64-unknown-linux-musl.tar.xz
curl -LO https://github.com/OpenBackbone/otti/releases/download/v0.4.1/otti-cli-x86_64-unknown-linux-musl.tar.xz.sha256
sha256sum -c otti-cli-x86_64-unknown-linux-musl.tar.xz.sha256
tar --strip-components=1 -xJf otti-cli-x86_64-unknown-linux-musl.tar.xz
sudo install -m 0755 otti /usr/local/bin/otti
```

The server also ships as a container image for `linux/amd64` and `linux/arm64`:

```sh
docker run -d --name otti-server -p 127.0.0.1:8787:8787 \
  -v otti-server-state:/var/lib/otti ghcr.io/openbackbone/otti-server:0.4.1
```

To build from source, run `cargo build --workspace --locked` (Rust is pinned by
`rust-toolchain.toml`; a C compiler is needed).

The [server](crates/otti-server/README.md) and
[agent](crates/otti-agent/README.md) READMEs cover configuration, service units
for systemd and launchd, backup, upgrade and rollback.

## Everyday use

Point the CLI at your server once with `otti connect <server-url> --token-file <token-file>`;
[CLI settings](docs/reference.md#cli-settings) covers tokens, config resolution and environment variables.

Then inspect, check and reserve what you touch:

```sh
otti where gateway                  # what is it, where does it run
otti impact gateway                 # what breaks if it goes down
otti change list                    # who is working on what
otti change open --intent "upgrade gateway firmware" --actor agent-a --touch gateway
otti change renew <change-id> --lease-seconds 1800
otti change close <change-id>       # or: otti change abandon <change-id>
otti check --host host-a --label io.otti.depends_on=db   # validate labels before merging
```

`--json` prints the API response for scripts and agents. A conflicting
`change open` exits `3` and lists the change in the way.

## Full stack

Otti works standalone on any existing machines. If you want the complete
declarative homelab infrastructure built around it:

- [`OpenBackbone/otti-platform`](https://github.com/OpenBackbone/otti-platform):
  config validation and rendering, Traefik/Caddy/Authelia ingress, SSH deploy
  runner, Gitea/observability/Otti blueprints, and guided first tasks after
  setup.
- [`OpenBackbone/otti-dashboard`](https://github.com/OpenBackbone/otti-dashboard):
  read-only web UI for the live Otti graph, blast radius, open changes, and
  live container and probe status from Prometheus.

## Documentation

- [Reference](docs/reference.md): labels, node references, rules, metadata,
  agentless devices and CLI settings.
- [API guide](docs/api.md): tokens, errors and every `/v1` endpoint;
  [`openapi.json`](crates/otti-server/openapi.json) is the schema.
- [CI extension](docs/ci-extension.md): check labels in pull requests with
  `otti check`.
- [Server](crates/otti-server/README.md) and
  [agent](crates/otti-agent/README.md) runbooks.
- [Contributing](CONTRIBUTING.md): build, test, coding style, releases and the
  synthetic-data rule.

## Security

Don't open a public issue for a suspected vulnerability. Use the Security tab's
"Report a vulnerability" flow if it is enabled, or contact the maintainers
privately. Fixes ship in a new patch release; use the latest one.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
