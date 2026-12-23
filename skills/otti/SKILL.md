---
name: otti
description: Check the blast radius and reserve it with an Otti change before touching shared infrastructure (hosts, VMs, containers, services, routes, devices), and set Otti up for a new homelab or small infrastructure. Use before restarting, upgrading, reconfiguring, moving or deleting anything other agents or people depend on; when asked what runs where, what breaks if something fails or who is working on what; when an otti command returns 409 change_conflict; when declaring io.otti.* labels; or when asked to install or enroll Otti.
---

## Setup

Otti not installed yet, or a new host or device to add: follow
[setup.md](setup.md). Declaring dependencies, routes or metadata, or checking
labels in CI: [declarations.md](declarations.md).

## Tokens

- Use the narrowest token that does the job: `read` to look, `write` to open
  and close changes, `admin` only for tokens, enrollment and conflict
  resolution.
- Point the CLI at the server and your token with `otti connect <server-url>
  --token-file <token-file>`, or per command with `--server`/`OTTI_SERVER` and
  `--token-file`/`OTTI_TOKEN_FILE`. `otti connect` writes
  `~/.config/otti/config.yaml` after checking the server and token. Never print
  a token or paste it into an issue, log or chat.
- The bootstrap `admin.token` belongs to the operator. Don't use it for
  everyday changes unless the user gives it to you for that.

## Before every change

1. **Find it.** `otti where <name>` shows the node's public ID, kind and where it
   runs. No match: try `otti where --metadata designation=<value>` or read
   `otti graph`, and ask the user which node they mean.
2. **Measure it.** `otti impact <node>` lists everything that breaks if the
   node goes down. Tell the user when the list holds things outside the task.
3. **Look around.** `otti change list` shows open changes. One that overlaps
   yours means someone else is working there.
4. **Reserve it.** Open a change on every node you will touch:

   ```sh
   otti change open --intent "<what and why>" --actor <your agent or session name> \
     --touch <node> [--touch <node>...] --lease-seconds <expected duration> --json
   ```

   Keep the returned change ID and check its `blast_radius`. If the radius
   includes the host or network path you rely on to act (your host, gateway,
   DNS, proxy or mesh path), tell the user before touching anything, expect to
   lose connectivity, and do not assume you can act after that point.
5. **Do the work.** Run `otti change renew <id> --lease-seconds <n>` before the
   lease runs out on long work. A lapsed lease frees the radius for others.
6. **Verify.** Check that the nodes you touched are `alive` again (`otti where`)
   and that their dependents still work.
7. **Release.** `otti change close <id>` when the work is done;
   `otti change abandon <id>` when you stop without finishing. Never leave a
   change open when you end your turn.

Read-only work (looking, diagnosing without restarting) needs no change.

## When the change is refused

`change open` exits `3` with `409 change_conflict` and the IDs of the
overlapping changes.

- Run `otti change show <id>` for each: intent, actor and lease.
- Tell the user who holds the radius and why, then wait or narrow your touches
  to nodes outside it.
- Use `--override-reason` only when the user explicitly agrees to work over the
  other change. Never override on your own.
- A conflicting change that looks stale is still not yours: ask the user, or
  wait for its lease to expire.

## Other errors

| Exit | Meaning | Do |
| --- | --- | --- |
| `1` | No match, an ambiguous name, a change no longer open, or an error from `otti check`. | Use a full public ID from the candidates; reopen a lapsed change. |
| `2` | Usage error, bad token or unreachable server, or no server or token configured. | Check `otti connect`, `--server`/`OTTI_SERVER` and the token file. Don't guess a token. |

## Learn more

[docs/reference.md](https://github.com/OpenBackbone/otti/blob/main/docs/reference.md)
covers labels, references and rules;
[docs/api.md](https://github.com/OpenBackbone/otti/blob/main/docs/api.md) the
HTTP API.
