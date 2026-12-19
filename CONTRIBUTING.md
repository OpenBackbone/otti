# Contributing to otti

## Prerequisites

- Rust `1.100.1`, pinned by [`rust-toolchain.toml`](rust-toolchain.toml) with
  the `rustfmt` and `clippy` components. With rustup installed, the pinned
  toolchain is selected automatically in this repository.
- Linux or macOS. A C compiler is required for bundled SQLite and `aws-lc-sys`
  (Xcode Command Line Tools on macOS; `build-essential` or a `cc` toolchain on
  Linux). The workspace uses rustls with the platform certificate verifier, so
  no OpenSSL development package is required.
- Optional: Docker for building the container image.
- Optional: cargo-dist `0.34.0` when checking the generated release workflow
  (`dist generate --check`).
- Optional: `cargo-deny` for license, source, ban and advisory checks matching
  CI (`deny.toml`).

## Build and test

Run the same commands as
[`.github/workflows/ci.yml`](.github/workflows/ci.yml). CI sets
`RUSTFLAGS=-D warnings` and `RUSTDOCFLAGS=-D warnings`; the workspace also warns
on missing docs and forbids unsafe code.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
cargo test -p otti-core --release --locked -- --ignored
cargo doc --workspace --no-deps --locked
```

The `otti-core` and `otti-cli` boundaries are checked with `cargo tree`:
neither may depend on `tokio`, `hyper` or `axum`.

```sh
for crate in otti-core otti-cli; do
  tree="$(cargo tree -p "$crate" -e normal --locked)"
  if printf '%s\n' "$tree" | grep -Eq '(^|[^[:alnum:]_-])(tokio|hyper|axum)([^[:alnum:]_-]|$)'; then
    echo "$crate must not depend on tokio, hyper or axum"
    printf '%s\n' "$tree"
    exit 1
  fi
done
```

Dependency policy and advisories are checked with:

```sh
cargo deny check
cargo deny check advisories
```

Check that the generated release workflow matches
[`dist-workspace.toml`](dist-workspace.toml) with cargo-dist `0.34.0`:

```sh
dist generate --check
```

## Coding style

Follow [`AGENTS.md`](AGENTS.md): readable verb-first names, comments that state
what a construct is for, no hard-coded domain values (put shared values in
`constant.rs`), functions that contain only logic and stay small, flat branches,
and templates/test data stored in files. Workspace lints forbid `unsafe` and
unused dependencies and warn on `missing_docs` and all Clippy lints.
Server-side code must stay unwind: the release profile relies on panic
isolation so a panic in one request does not abort the whole server.

## Synthetic data

All committed tests, fixtures, examples and documentation must use synthetic
data only. Never commit real hostnames, IP addresses, domains, inventory, logs,
tokens, passwords or other credentials. Use `.example.test` domains (for
example `otti.example.test` and `app.example.test`), placeholder UUIDs, MAC
addresses and serials, and obviously fake tokens.

## Pull requests and review

- Work on a branch and open a pull request against `main`. Do not push directly
  to `main`.
- Reference the issue in the PR body with `Refs #N` (or the cross-repo form) or
  `Closes #N` when merging the PR should close it.
- Keep the change focused, include tests for behavior changes and make sure
  every CI job passes.
- Branch protection requires the single `ci` status check, which is the
  aggregator job at the end of
  [`.github/workflows/ci.yml`](.github/workflows/ci.yml). It waits on `needs`.
  When adding or renaming a CI job, add it to the `ci` job's `needs` list so the
  required check waits for it.
- Review asks for the full diff to be read and the change to be exercised, not
  just compiled. Address review comments before merging.

## Release process

1. Bump `[workspace.package].version` in [`Cargo.toml`](Cargo.toml) and refresh
   `Cargo.lock` (for example with `cargo update --workspace` or a non-`--locked`
   `cargo check --workspace`), then commit both.
2. Merge the version bump to `main` after CI passes.
3. Push a tag `v<version>` matching the workspace version, for example
   `v0.1.0`, on the merged commit.
4. The release workflow builds the archives for `aarch64-apple-darwin`,
   `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, their checksums
   and the release smoke gate before the GitHub Release is published. The smoke
   job verifies the x86_64 Linux archives and, when a previous release exists,
   runs `scripts/upgrade-rollback-test.sh` (backup, upgrade and rollback) from
   that release; the first release skips the script. Verify the Release
   workflow succeeded, the GitHub Release contains the archives for every
   target and the checksum files, and the container workflow published
   `ghcr.io/openbackbone/otti-server` for `linux/amd64` and `linux/arm64` with
   the version tag and, for non-prerelease versions, `latest`.

## Migration checklist

When changing the database schema, API, configuration or storage behavior:

- Add a new numbered SQL migration under `crates/otti-core/migrations/`, add
  its `*_MIGRATION_SQL` `include_str!` constant in
  `crates/otti-core/src/constant.rs`, register it in `migrations()` in
  `crates/otti-core/src/store.rs`, update the schema version constants in
  `crates/otti-core/src/constant.rs`, and add or update migration tests in
  `crates/otti-core/tests/store.rs`, `crates/otti-core/tests/tokens.rs` or
  `crates/otti-core/tests/changes.rs`. Never rewrite an existing migration
  that has shipped; add the next one.
- Keep upgrade and rollback working: an older binary must still refuse a newer
  schema with exit code `1` and a `migration error` (`too high`), and rollback
  relies on restoring the pre-upgrade `otti-server backup`. The upgrade/rollback
  test script compares `PRAGMA user_version` before and after the upgrade: it
  asserts the refusal and an unchanged database hash only when the schema version
  advanced, and still verifies data and token preservation and backup restore on
  every release.
- Run the upgrade/rollback test script with the old server, new server, CLI and
  scratch directory:

  ```sh
  scripts/upgrade-rollback-test.sh <old-otti-server> <new-otti-server> <otti-cli> <work-dir>
  ```

- If the API changes, regenerate the committed OpenAPI document
  (`crates/otti-server/openapi.json`) and commit it:

  ```sh
  OTTI_UPDATE_OPENAPI=1 cargo test -p otti-server --test openapi
  ```

- If the agent configuration changes, update `config.example.yaml`, regenerate
  the committed schema, and update the docs:

  ```sh
  OTTI_UPDATE_AGENT_SCHEMA=1 cargo test -p otti-agent generated_schema_matches_committed_file
  ```

- If the CLI inventory format changes, regenerate its schema too:

  ```sh
  OTTI_UPDATE_INVENTORY_SCHEMA=1 cargo test -p otti-cli generated_schema_matches_committed_file
  ```

- Update the affected READMEs, configuration examples and defaults table in the
  same change, then run the full build and test commands above.
