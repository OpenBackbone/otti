# Declare dependencies, routes and metadata

Otti draws an edge only when something declares it. Put declarations next to the
code that creates the node, so they change in the same commit: Compose labels in
`compose.yaml`, agent config for the host and native services, the inventory for
devices. The full grammar is in
[docs/reference.md](https://github.com/OpenBackbone/otti/blob/main/docs/reference.md).

## What to declare

| You know that | Declare on the dependent node |
| --- | --- |
| `web` needs `db` to work | `io.otti.depends_on.db.target: db` |
| an app needs a service on another host | `io.otti.depends_on.auth.target: svc:host-b/auth/server` |
| a native service needs its host's network | `io.otti.depends_on: host:host-a` |
| `app.example.test` is served by `web` through a proxy | `io.otti.route.public.host: app.example.test` and `io.otti.route.public.via: svc:edge-a/proxy/caddy` |
| what a node is for, and who may reach it | `io.otti.metadata.designation: <purpose>`, `io.otti.metadata.access_scope: <who>` |

Compose `depends_on` inside one project already becomes a `startup` edge; declare
`io.otti.depends_on` only when the dependency matters at run time or crosses
projects or hosts.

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

## References

| Write | For |
| --- | --- |
| `db` | a service in the same Compose project on the same host |
| `other-project/db` | a service in another project on the same host |
| `svc:<host>/<project>/<service>` | a Compose service anywhere |
| `ext:<host>/<name>` | a native service of a host |
| `host:<host>` | a host itself |

Read the exact public IDs from `otti where` or `otti graph`; don't guess them.

## Metadata

- Values are strings. Keys starting with `agent.`, `docker.` or `proxy.` are
  reserved and ignored.
- A label beats config or inventory metadata for the same key.
- Keep it small: a node's metadata may not exceed 8 KiB.
- Agree on values for `designation` and `access_scope` with the user and reuse
  them, so `otti where --metadata designation=<value>` finds every match.

## Check before merging

Validate labels against the live graph before you commit or deploy them:

```sh
otti check --host host-a --group app \
  --label io.otti.depends_on.db.target=db \
  --label io.otti.route.public.via=svc:edge-a/proxy/caddy
```

Exit `0` means no errors; `1` lists errors such as `ref.dangling` (the target
doesn't exist) or `route.duplicate_host`. Fix them; don't deploy a dangling
reference. To run this in pull requests with a `read` token, use
[docs/ci-extension.md](https://github.com/OpenBackbone/otti/blob/main/docs/ci-extension.md).

After deploy, `otti graph` should show no new violations and `otti impact` of
the dependency should list the new dependent.
