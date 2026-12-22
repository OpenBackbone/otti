# API guide

`otti-server` serves a JSON API under `/v1`. The `otti` CLI, `otti-agent` and
your own tools all use it. This guide groups the endpoints by what you want to
do; the authoritative schema with every field is
[`crates/otti-server/openapi.json`](../crates/otti-server/openapi.json)
(OpenAPI 3.1). Examples use synthetic names and the default address
`http://127.0.0.1:8787`.

## Basics

### Authentication

Every endpoint except `GET /v1/meta` needs a bearer token:

```sh
curl -H "Authorization: Bearer $(cat read.token)" http://127.0.0.1:8787/v1/graph
```

Tokens look like `otti_<id>_<secret>`. The secret is shown once, when the token
is created. Each token has one scope:

| Scope | Allows | Typical holder |
| --- | --- | --- |
| `read` | Look up nodes, graph, impact and changes; check labels. | dashboards, CI, agents that only look |
| `write` | Everything `read` allows, plus open, renew, close and abandon changes. | agents that change things |
| `admin` | Everything `write` allows, plus tokens, join tokens, identity links and conflicts; may close any change. | the operator |
| `join` | Exchange itself once for a `collect` token (`POST /v1/join`). | a new `otti-agent` |
| `collect` | Send reports, heartbeats and leaving notices for one reporter. | one `otti-agent` or one agentless device |

The server creates the first admin token in `<state_dir>/admin.token` on its
first start. Use it to create narrower tokens and keep it private.

### Errors

Errors use [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457)
`application/problem+json`. `code` is stable; branch on it, not on `title` or
`detail`.

```json
{
  "type": "about:blank",
  "title": "Change conflict",
  "status": 409,
  "detail": "the change overlaps open changes; see conflicts",
  "code": "change_conflict",
  "conflicts": ["5ea89876-e0a9-4364-a53e-e257a71e595d"]
}
```

| Code | Status | Meaning |
| --- | --- | --- |
| `invalid_request` | 400 | The request body or query is malformed. |
| `unauthorized` | 401 | Missing, unknown, expired or revoked token. |
| `forbidden` | 403 | The token's scope does not allow this endpoint. |
| `not_found` | 404 | No such path or resource. |
| `method_not_allowed` | 405 | Wrong HTTP method for the path. |
| `payload_too_large` | 413 | The body exceeds `max_request_body_bytes`. |
| `metadata_too_large` | 413 | A node's metadata exceeds `core.max_metadata_bytes`. |
| `impact_root_not_found` | 404 | The impact root matches no node. |
| `impact_root_ambiguous` | 409 | The impact root matches several nodes; see `candidates`. |
| `change_touch_not_found` | 404 | A touch matches no node. |
| `change_touch_ambiguous` | 409 | A touch matches several nodes; see `candidates`. |
| `change_conflict` | 409 | The change's blast radius overlaps open changes; see `conflicts`. |
| `change_not_found` | 404 | No change has this ID. |
| `change_not_open` | 409 | The change is closed, abandoned or its lease expired. |
| `change_invalid_lease` | 400 | The lease is zero or above `core.max_change_lease_seconds`. |
| `join_token_invalid` | 401 | The join token is unknown, used or expired. |
| `unknown_instance` | 409 | A conflict resolution names an instance the server doesn't know. |
| `unsupported_report_format` | 400 | A report uses a format this server doesn't read. |
| `internal_error` | 500 | A server bug; the detail is logged, not returned. |

### Caching

`GET /v1/graph`, `/v1/nodes`, `/v1/impact` and `/v1/changes` return a strong
`ETag`. Send it back in `If-None-Match` to get `304 Not Modified` while nothing
changed; poll cheaply this way instead of diffing JSON.

### Nodes and edges

Every node has an internal `id` and a human `public_id` such as `host-a`,
`host-a/app/web` (host, group, name) or `app.example.test` (a route). Lookups,
impact roots and change touches accept a public ID, an alias or an internal ID,
and match exactly. Edges read "`from` relates to `to`":

| Edge kind | Meaning |
| --- | --- |
| `hosts` | `from` runs `to` (a host and its containers, VMs or services). |
| `depends_on` | `from` needs `to`, declared with `io.otti.depends_on`. |
| `startup` | `from` starts after `to`, from Compose `depends_on`. |
| `route_destination` | Route `from` ends at `to`. |
| `route_via` | Route `from` passes through `to`. |

Impact follows edges backwards: when a node fails, everything that is hosted by
it, depends on it or is routed through it is affected, transitively.

## Look up

| Endpoint | Scope | Returns |
| --- | --- | --- |
| `GET /v1/graph` | read | The whole graph: `revision`, `nodes`, `edges`, `violations`. |
| `GET /v1/nodes?query=<id>` | read | Nodes matching a public ID, alias or internal ID. |
| `GET /v1/impact?root=<id>` | read | Every node affected if `root` fails, with the shortest path to each. |
| `GET /v1/meta` | none | `api_version` and `server_version`. |

`/v1/graph` and `/v1/nodes` accept repeatable `metadata.<key>=<value>` filters
(exact match, combined with AND); `/v1/nodes` needs a `query`, a filter or both.
See [reference.md](reference.md#filters).

```sh
curl -H "Authorization: Bearer $TOKEN" \
  "http://127.0.0.1:8787/v1/impact?root=gateway"
```

```json
{
  "entries": [
    {
      "node": "55c647ac9d25f5b09dec8466b9490436#service:dns",
      "public_id": "gateway/default/dns",
      "path": [
        { "edge": "hosts", "node": "55c647ac9d25f5b09dec8466b9490436#service:dns" }
      ]
    },
    {
      "node": "route:app.example.test",
      "public_id": "app.example.test",
      "path": [
        { "edge": "hosts", "node": "55c647ac9d25f5b09dec8466b9490436#service:proxy" },
        { "edge": "route_destination", "node": "route:app.example.test" }
      ]
    }
  ]
}
```

## Coordinate changes

A change reserves the blast radius of the nodes it touches: the touched nodes
plus their impact. While it is open, any other change whose radius overlaps is
refused with `409 change_conflict`. A change ends when its owner closes or
abandons it, or when its lease runs out.

| Endpoint | Scope | Does |
| --- | --- | --- |
| `GET /v1/changes` | read | Lists open changes. |
| `GET /v1/changes/{id}` | read | Shows one change in any state. |
| `POST /v1/changes` | write | Opens a change; `201` with the change and its grouped blast radius, or `409`. |
| `POST /v1/changes/{id}/renew` | write | Extends the lease (owner or admin). |
| `POST /v1/changes/{id}/close` | write | Marks the work done (owner or admin). |
| `POST /v1/changes/{id}/abandon` | write | Releases the change without finishing (owner or admin). |

```sh
curl -H "Authorization: Bearer $WRITE_TOKEN" -H 'Content-Type: application/json' \
  -d '{"intent":"upgrade gateway firmware","actor":"agent-a","touches":["gateway"],"lease_seconds":1800}' \
  http://127.0.0.1:8787/v1/changes
```

`201` returns the change fields flattened at the top level plus `blast_radius`
grouped by touched source. Each source lists its affected nodes with the
shortest path from the source; every touched node is excluded from every
source's entries. Other change endpoints return the plain change without
`blast_radius`.

```json
{
  "id": "5ea89876-e0a9-4364-a53e-e257a71e595d",
  "intent": "upgrade gateway firmware",
  "actor": "agent-a",
  "state": "open",
  "touches": [
    { "text": "gateway", "node": "55c647ac9d25f5b09dec8466b9490436" }
  ],
  "owner_token_id": "0123456789abcdef0123456789abcdef",
  "opened_at": "2026-01-01T00:00:00Z",
  "expires_at": "2026-01-01T01:00:00Z",
  "lease_seconds": 3600,
  "closed_at": null,
  "override_reason": null,
  "overrides": [],
  "blast_radius": [
    {
      "node": "55c647ac9d25f5b09dec8466b9490436",
      "public_id": "gateway",
      "entries": [
        {
          "node": "55c647ac9d25f5b09dec8466b9490436#service:proxy",
          "public_id": "gateway/default/proxy",
          "path": [
            { "edge": "hosts", "node": "55c647ac9d25f5b09dec8466b9490436#service:proxy" }
          ]
        }
      ]
    }
  ]
}
```

| Field | Required | Meaning |
| --- | --- | --- |
| `intent` | yes | What the change does, in words a person understands. |
| `actor` | yes | Who makes it, e.g. an agent or session name. |
| `touches` | yes | Nodes the change touches. |
| `lease_seconds` | no | Lease length; default `core.change_lease_seconds` (1 hour). |
| `override_reason` | no | Opens the change despite overlaps; the overridden IDs are recorded. Use only when a person agreed. |

The owner is the token that opened the change; another token with `write` scope
gets `403` on renew, close or abandon.

## Validate labels

`POST /v1/check` (read) answers "which violations would these `io.otti.*` labels
raise on a node on this host?" without storing anything. CI uses it before
merging; see [ci-extension.md](ci-extension.md).

```json
{ "host": "host-a", "group": "app", "labels": { "io.otti.depends_on": "db" } }
```

The response is `{"violations": [...]}`, each with `rule`, `severity`, `key`,
`value` and `candidates`. The rules are listed in
[reference.md](reference.md#rules).

## Administer

All admin scope.

| Endpoint | Does |
| --- | --- |
| `POST /v1/tokens` | Creates a `read`, `write`, `admin` or `collect` token: `{"scope": "read", "ttl_seconds": 86400}`. `collect` needs `reporter_id`. |
| `GET /v1/tokens` | Lists token metadata, never secrets. |
| `DELETE /v1/tokens/{id}` | Revokes a token. |
| `POST /v1/join-tokens` | Creates a single-use join token for a new agent; default lifetime 15 minutes. |
| `POST /v1/identity-links` | Confirms that a self-reporting VM is a given child in its host's report, resolving `identity.proposed`. |
| `DELETE /v1/identity-links/{subject_reporter}` | Removes that decision. |
| `POST /v1/conflicts/resolve` | Picks the current instance when two agents report as the same reporter (node state `conflict`). |

## Agent reporting

Used by `otti-agent` and by `otti enroll`/`otti refresh`; you don't call these
unless you write your own reporter.

| Endpoint | Token | Does |
| --- | --- | --- |
| `POST /v1/join` | join | Exchanges the join token for a `collect` token bound to the reporter's identity. |
| `POST /v1/reports` | collect | Replaces the reporter's full snapshot: its self node and children. |
| `POST /v1/heartbeat` | collect | Renews the reporter's lease; the reply may ask for a full snapshot. |
| `POST /v1/leaving` | collect | Announces a planned shutdown, so the node reads `stopped`, not `lost`. |

A node's `state` is `alive`, `stopped` (left on purpose or not running), `lost`
(heartbeats stopped), `unknown` (a route, a child whose host isn't alive, or an
agentless device past its TTL) or `conflict` (two agent instances claim it).
