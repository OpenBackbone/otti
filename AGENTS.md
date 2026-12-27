# Agent instructions for otti

## Coding style

These rules come from owner review. Follow them in every crate, including tests.

### Names a stranger can read

Write code that someone new to this domain can read without comments.

- Functions and methods are named with verbs: `build_model`, `get_name`,
  `convert_to_wire`. Getters use `get_`; conversions use a verb (`convert_to_*`,
  `build_*`), not `to_*`.
- Every name is spelled out: `heartbeat`, not `hb`; `config`, not `cfg`;
  `ttl_seconds`, not `ttl_s`. Acronyms that are public knowledge (DNS, UUID, MAC,
  JSON, SQL, HTTP, API, TTL, ID) are fine.

Use your judgement; no tool checks this.

### Comments say what a construct is for

A doc comment on a type, function, constant or field states its purpose in one or
two sentences. It doesn't restate the logic, list steps, or explain how the body
works: the code shows that. A short `//` comment inside a body is for a reason the
code can't show (why a branch exists, why a library wasn't used).

```rust
// Wrong
/// Looks up the lease, checks whether the instance is current, and if it is,
/// renews last_seen_at; otherwise it compares against the superseded instance …
fn apply_heartbeat(/* .. */)

// Right
/// Applies a heartbeat to the reporter's lease.
fn apply_heartbeat(/* .. */)
```

### No hard-coded values

A value written once in code is invisible to the next agent, who will then repeat it
or contradict it. So every value that carries meaning is a named constant, defined
once and reused everywhere, tests included:

- strings and numbers: keys, names, placeholders, label names, defaults, timeouts;
- fixed lists (`["", "-wal", "-shm"]`, table names, rule IDs);
- the parts a string is built from (prefixes, separators, suffixes, file names). Rust's
  `format!` needs a literal pattern, so keep the pattern to placeholders and take every
  fixed piece from a constant, or use a library that builds the value (`tempfile`
  instead of a hand-built temp path).

Where constants live:

- Each crate keeps its constants (`const` and `static`) in `src/constant.rs`, a
  public module (`pub mod constant`), so other crates and integration tests import a
  value instead of redefining it.
- Values only tests use go in `tests/common/constant.rs` (`mod common;` in each test
  file). Before adding one there, check whether the crate already defines it.
- Before adding a constant, search the `constant.rs` files. Reuse an existing one;
  never define the same value twice under two names.

```rust
// src/constant.rs
/// Key of `node_identity`; fixed so the hash is specific to Otti.
pub const NODE_IDENTITY_KEY: &[u8] = b"otti-node-identity-v1";

// src/hash.rs
use crate::constant::NODE_IDENTITY_KEY;

// Wrong (test): a TTL the crate already defines, and a hidden list
let ttl = Duration::seconds(45);
for suffix in ["", "-wal", "-shm"] { /* .. */ }

// Right (test)
let ttl = Duration::seconds(DEFAULT_HEARTBEAT_TTL_S.into());
for suffix in SQLITE_FILE_SUFFIXES { /* .. */ }
```

Name the whole value (`GRAPH_FIXTURES_GLOB = "fixtures/graph/*.yaml"`). Split it
into parts only when a part is reused elsewhere.

Not constants: values that only name what one test checks inside its assertion, and
`0`, `1` or an empty collection used as such.

### Functions hold only logic

Don't define items inside functions or other items: no nested `struct`, `enum`,
`fn`, `const`, `static` or `use`. Declare them at module level, private if nothing
else needs them.

```rust
// Wrong
pub fn snapshot_hash(report: &Report) -> String {
    #[derive(Serialize)]
    struct Hashed<'a> { /* .. */ }
    // ..
}

// Right
#[derive(Serialize)]
struct Hashed<'a> { /* .. */ }

pub fn snapshot_hash(report: &Report) -> String {
    // ..
}
```

### Flat branches

Keep condition branches flat. Prefer `match` (with guards or a small enum that names
the cases) over `if`/`else if`/`else` chains; where a `match` doesn't fit, use
separate `if`s that return early instead of `else`. `let … else` for an early return
is fine.

```rust
// Wrong
if row.instance_id == hb.instance_id {
    // ..
} else if row.superseded_instance_id == Some(hb.instance_id) {
    // ..
} else {
    // ..
}

// Right
match instance_role(&row, hb.instance_id) {
    InstanceRole::Current => renew_lease(row, hb, now),
    InstanceRole::Superseded => flag_superseded_heartbeat(row, hb, now, ttl),
    InstanceRole::Other => supersede_instance(row, hb, now),
}
```

### Keep functions small

If a function grows past what reads comfortably on one screen or needs nested
state or branches, extract module-level helpers or a small state type. The entry
function should show the flow at a glance. Tests follow the same rule.

### Tests live in `tests/`

Tests go in `crates/<crate>/tests/*.rs` and call only the crate's public API; no
`#[cfg(test)]` or `#[test]` under `src/` (the `test-layout` CI job fails on one).
Reach failure paths through a public seam, such as a constructor that takes a
spawner (`BollardDockerSource::with_spawner`), not through private access.

### Templates and test data live in files

Don't embed JSON, YAML, SQL or other templates in Rust string literals. Put them in
files and load them: `include_str!` for data compiled in, or a read at test time.
Variants of a template (a broken report, an extra field) are files of their own, not
`str::replace` on a literal.

- Test data: `crates/<crate>/tests/data/` (fixtures with snapshots:
  `tests/fixtures/`).
- SQL schema: `crates/<crate>/migrations/`. SQL queries: one file per query in
  `crates/<crate>/sql/`, loaded with `include_str!` into a constant in `constant.rs`.

Short values inside an assertion (`"02:00:00:aa:bb:01"`) are not templates.
