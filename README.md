# otti
A shared, live map of your infrastructure for people and agents: look up the graph, check blast radius and coordinate changes.

Otti is being rebuilt. Nothing here is usable yet.

## Layout

A Cargo workspace with one crate per folder under `crates/`:

| Crate | Holds |
|---|---|
| `otti-api` | Wire types of the API. Depends on no other workspace crate |
| `otti-core` | Graph, storage and rules. Only the server may depend on it |

The server, agent and CLI crates are added with their first code.

## Checks

The toolchain is pinned in `rust-toolchain.toml`; rustup installs it on first use. CI runs the same commands:

```sh
cargo fmt --all --check
RUSTFLAGS="-D warnings" cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
cargo deny check   # https://github.com/EmbarkStudios/cargo-deny
```

## Synthetic data only

Examples, fixtures, tests and docs use synthetic names only: `host-a`, `vm-a1`, `app.example.test`, `192.0.2.0/24`. Never commit a real hostname, address, domain or credential.
