# CI extension

## Purpose

Otti's label rules can run in a pull request pipeline before a Compose change
is merged. A CI job extracts the `io.otti.*` labels from the changed Compose
service and asks the Otti server's label checker (`POST /v1/check`) whether the
candidate labels would add violations against the stored graph. The job fails
on non-zero exit so broken references, malformed labels or conflicting labels
are caught in review. The design record for this extension is in
`homelab/Agents#98` §7.

The check is read-only: the server evaluates candidate labels without storing a
report or changing the graph. The CI token only needs the `read` scope. Create a
read-scoped token through the admin API (`POST /v1/tokens` with
`"scope": "read"`) and store it as a repository secret; do not put the admin
token in CI.

## Example workflow

The example sends labels from `compose.yaml` for a synthetic host `host-a` in
group `app` to `otti.example.test`. Replace the host, group, Compose file path
and secret name with your own values. The matrix is a single Linux job; the
workflow assumes `otti` is installed on `PATH` (the step below installs it from
a release) and uses the CLI environment variables `OTTI_SERVER` and
`OTTI_TOKEN_FILE`.

```yaml
name: otti-labels

on:
  pull_request:
    paths:
      - "compose.yaml"
      - ".github/workflows/otti-labels.yml"

permissions:
  contents: read

env:
  OTTI_SERVER: https://otti.example.test
  OTTI_HOST: host-a
  OTTI_GROUP: app
  COMPOSE_FILE: compose.yaml

jobs:
  check-labels:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1

      - name: Install otti CLI
        env:
          OTTI_VERSION: 0.1.0
        run: |
          base="https://github.com/OpenBackbone/otti/releases/download/v${OTTI_VERSION}"
          archive="otti-cli-x86_64-unknown-linux-musl.tar.xz"
          curl -fsSLO "${base}/${archive}"
          curl -fsSLO "${base}/${archive}.sha256"
          sha256sum -c "${archive}.sha256"
          mkdir -p otti-cli
          tar --strip-components=1 -xJf "${archive}" -C otti-cli
          sudo install -m 0755 otti-cli/otti /usr/local/bin/otti

      - name: Write Otti read token
        env:
          OTTI_READ_TOKEN: ${{ secrets.OTTI_READ_TOKEN }}
        run: |
          install -m 0600 /dev/null "${RUNNER_TEMP}/otti.token"
          printf '%s\n' "${OTTI_READ_TOKEN}" > "${RUNNER_TEMP}/otti.token"

      - name: Extract io.otti.* labels from Compose
        run: |
          docker compose -f "${COMPOSE_FILE}" config --format json > compose.json
          mkdir -p "${RUNNER_TEMP}/otti-labels"
          python3 - "${RUNNER_TEMP}/otti-labels" <<'PY'
          import json
          import pathlib
          import sys

          out = pathlib.Path(sys.argv[1])
          compose = json.loads(pathlib.Path("compose.json").read_text())
          for index, (_name, service) in enumerate(sorted(compose.get("services", {}).items())):
              raw = service.get("labels") or {}
              if isinstance(raw, list):
                  raw = dict(item.split("=", 1) for item in raw if "=" in item)
              labels = {
                  key: str(value)
                  for key, value in raw.items()
                  if key.startswith("io.otti.")
              }
              if labels:
                  (out / f"{index}.json").write_text(json.dumps(labels))
          PY

      - name: Check candidate labels against Otti
        env:
          OTTI_TOKEN_FILE: ${{ runner.temp }}/otti.token
        run: |
          shopt -s nullglob
          labels_files=("${RUNNER_TEMP}"/otti-labels/*.json)
          for labels in "${labels_files[@]}"; do
            if ! otti check --host "${OTTI_HOST}" --group "${OTTI_GROUP}" --labels "${labels}"; then
              echo "::error::Otti label check failed for ${labels}"
              exit 1
            fi
          done
```

Notes on the example:

- Release archives have a single top-level directory named after the archive
  stem (for example `otti-cli-x86_64-unknown-linux-musl/`); the install step
  uses `tar --strip-components=1` to strip it before installing `otti`.
- `docker compose config --format json` resolves the Compose file (including
  anchors, environment and both label forms) into JSON; the Python step keeps
  only keys starting with `io.otti.`. If you parse YAML directly instead,
  handle both the mapping form
  (`labels: {io.otti.depends_on: db}`) and the list form
  (`labels: ["io.otti.depends_on=db"]`).
- The check loop runs an explicit
  `if ! otti check ...; then ... exit 1; fi`, so any non-zero exit from
  `otti check` fails the job regardless of shell `set -e` behavior. The loop
  checks each service's labels independently.
- `--group` is optional when the candidate node has no group. `--host` is the
  public ID of the host the candidate node runs on.

## Labels input

`otti check` has these inputs:

- `--host <public-id>` (required): public ID of the host the candidate node
  runs on.
- `--group <name>` (optional): group of the candidate node.
- `--labels <path>`: path to a flat YAML or JSON map of string to string
  candidate labels. `--labels -` reads the map from standard input.
- `--label key=value`: one candidate label; may repeat.
- `--json`: print the raw `LabelCheckResponse` as JSON instead of one
  `severity rule ...` line per violation.

At least one of `--labels` or `--label` is required. `--label` arguments are
applied after the labels file, in order, so later `--label` values override
earlier ones and file entries with the same key. The input is a flat map, not a
nested YAML object; malformed maps or `--label` arguments fail with a usage
error (exit code `2`). Only keys starting with `io.otti.` are interpreted; other
labels are ignored. Unknown `io.otti.*` keys and malformed keys, values,
references or aliases are reported as rule violations (`label.unknown_key`,
`label.malformed`, `ref.*` and related rules), as are unresolved or ambiguous
references and duplicate routes. Rule severities come from the server's
`core.severities` configuration; by default `label.unknown_key` is a warning
and `label.malformed` is an error.

Examples using stdin and `--label` (with a node named `host-a` in the stored
graph; `io.otti.route.web.host` requires its matching `.via` label, and every
reference must resolve against the stored graph):

```sh
printf 'io.otti.depends_on: host:host-a\n' | otti check --host host-a --group app --labels -
otti check --host host-a --group app --label io.otti.depends_on=host:host-a
otti check --host host-a --group app \
  --label io.otti.route.web.host=app.example.test \
  --label io.otti.route.web.via=host:host-a
```

A route `.host` without its `.via` exits `1` with `label.malformed`; a reference
to a node absent from the graph (for example `--label io.otti.depends_on=db`
when `db` is not stored) exits `1` with `ref.dangling`.

## Failure behavior

`otti check` exits:

- `0` when the response contains no error-severity violations (warnings, or
  rules configured `off`/`warning`, are printed but do not fail);
- `1` when at least one violation has severity `error`;
- `2` for usage/configuration errors, a missing/unreadable token file, an
  invalid or expired token, HTTP errors from the server, or when the server is
  down or unreachable (connection failure/timeout).

Because the check contacts `otti.example.test` on every run, a violation or an
unavailable server fails the CI job; there is no offline fallback. Do not hide
the failure with `|| true` or `continue-on-error`. If Otti is down and the
change has been reviewed, the repository owner can merge the pull request by
hand and rerun the check once the server is reachable.
