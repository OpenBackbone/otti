# Agent instructions for otti

## Coding style

These rules come from owner review. Follow them in every crate, including tests.

### Constants live in `constant.rs`

Every crate keeps its constants (`const` and `static`) in `src/constant.rs`. Modules
import them from there. A literal that carries meaning (a key, a placeholder string, a
label name, a default) is a constant too.

```rust
// src/constant.rs
/// Key of `node_identity`; fixed so the hash is specific to Otti.
pub(crate) const NODE_IDENTITY_KEY: &[u8] = b"otti-node-identity-v1";

// src/hash.rs
use crate::constant::NODE_IDENTITY_KEY;
```

### Functions hold only logic

Don't define items inside functions or other items: no nested `struct`, `enum`,
`fn`, `const`, `static` or `use` (the `#[cfg(test)] mod tests` at the end of a
file is the one allowed nested module). Declare them at module level, private if
nothing else needs them.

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

### Templates and test data live in files

Don't embed JSON, YAML, SQL or other templates in Rust string literals. Put them in
files and load them: `include_str!` for data compiled in, or a read at test time.
Variants of a template (a broken report, an extra field) are files of their own, not
`str::replace` on a literal.

- Test data: `crates/<crate>/tests/data/` (fixtures with snapshots:
  `tests/fixtures/`).
- SQL: `crates/<crate>/migrations/`.

Short values inside an assertion (`"02:00:00:aa:bb:01"`) are not templates.
