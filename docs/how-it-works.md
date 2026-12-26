# How Otti works

Otti is a live map of your infrastructure and the place where the agents and
people changing it coordinate. Commands and their options are in `otti --help`;
this page covers what `--help` can't show.

## The pieces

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
  never connects to your hosts: everything is pushed to it, and it holds no
  host credentials.
- Dependencies and routes come from `io.otti.*` labels next to the code that
  creates them, so they are versioned with that code. Otti never guesses an
  edge. See the [reference](reference.md#labels).

## How agents avoid colliding

Before changing something, an agent checks its blast radius with `otti impact`,
then reserves it with `otti change open`. A second agent whose work overlaps an
open change is refused (HTTP `409 change_conflict`, CLI exit code `3`) and
gets the IDs of the changes in the way, so it waits or asks a person.

```mermaid
sequenceDiagram
  participant A as Agent A
  participant O as otti-server
  participant B as Agent B
  A->>O: impact gateway
  O-->>A: dns, proxy, app.example.test
  A->>O: change open --touch gateway
  B->>O: change open --touch app.example.test
  O-->>B: 409 change_conflict
  A->>O: change close
  B->>O: change open --touch app.example.test
  O-->>B: 201 change opened
```

Changes carry a lease, so a reservation left by a crashed agent expires on its
own. The [Otti skill](../skills/otti/SKILL.md) teaches agents this routine.

## Installing by hand

Agents normally do this through the [setup guide](../skills/otti/setup.md).
To do it yourself, download `otti`, `otti-agent` and `otti-server` for macOS or
Linux (x86_64 and arm64) from
[GitHub Releases](https://github.com/OpenBackbone/otti/releases); each archive
has a `.sha256` file. The server also ships as the container image
`ghcr.io/openbackbone/otti-server`. To build from source, see
[Contributing](../CONTRIBUTING.md).

The [server](../crates/otti-server/README.md) and
[agent](../crates/otti-agent/README.md) runbooks cover configuration, service
units, backup, upgrade and rollback.
