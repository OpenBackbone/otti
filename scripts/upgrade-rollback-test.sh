#!/usr/bin/env bash
set -euo pipefail

# Usage: upgrade-rollback-test.sh <old-otti-server> <new-otti-server> <otti-cli> <work-dir>
#
# Expected arguments:
#   old otti-server binary  - server binary from the version being upgraded from
#   new otti-server binary  - server binary from the version being upgraded to
#   otti CLI                - CLI binary under test
#   work dir                - scratch directory for the test state

SCRIPT_NAME="upgrade-rollback-test"
EXPECTED_ARGUMENT_COUNT=4

CONFIG_FORMAT_LINE="format: 1"
CONFIG_BIND_ADDRESS_LINE="bind_address: 127.0.0.1:0"
STATE_DIRECTORY_NAME="state"
CONFIG_FILE_NAME="server-config.yaml"
BACKUP_FILE_NAME="otti-backup.sqlite"
CLI_STATE_DIRECTORY_NAME="cli-state"

ADMIN_TOKEN_FILE_NAME="admin.token"
DATABASE_FILE_NAME="otti.sqlite"
SQLITE_SIDECAR_SUFFIXES=("-wal" "-shm")
PRIVATE_FILE_MODE="600"

LISTENING_LOG_PREFIX="otti-server listening on "
GRAPH_PATH="/v1/graph"
TOKENS_PATH="/v1/tokens"
READ_TOKEN_REQUEST_JSON='{"scope":"read"}'
CONTENT_TYPE_JSON="Content-Type: application/json"
AUTHORIZATION_PREFIX="Authorization: Bearer "
CURL_MAX_TIME_SECONDS="5"

MIGRATION_ERROR_TEXT="migration error"
TOO_HIGH_ERROR_TEXT="too high"
SCHEMA_VERSION_QUERY="PRAGMA user_version"
HTTP_STATUS_UNAUTHORIZED="401"

READY_ATTEMPTS=100
STOP_ATTEMPTS=100
POLL_INTERVAL_SECONDS="0.1"

SERVER_PID=""
RUN_DIRECTORY=""
SERVER_URL=""
OTTI_CLI=""
OLD_SERVER=""
NEW_SERVER=""
STATE_DIRECTORY=""
CONFIG_PATH=""
BACKUP_PATH=""
DATABASE_PATH=""
ADMIN_TOKEN_PATH=""
PRE_UPGRADE_TOKEN_FILE=""
POST_UPGRADE_TOKEN_FILE=""
CLI_STATE_DIRECTORY=""
ADMIN_TOKEN=""
POST_UPGRADE_TOKEN_ID=""
PRE_UPGRADE_SCHEMA_VERSION=""
POST_UPGRADE_SCHEMA_VERSION=""

usage() {
  echo "usage: $0 <old-otti-server> <new-otti-server> <otti-cli> <work-dir>" >&2
}

fail() {
  echo "${SCRIPT_NAME}: $*" >&2
  exit 1
}

cleanup() {
  local exit_status=$?
  if [ -n "$SERVER_PID" ] && kill -0 "$SERVER_PID" 2>/dev/null; then
    kill -TERM "$SERVER_PID" 2>/dev/null || true
    local attempt=0
    while kill -0 "$SERVER_PID" 2>/dev/null && [ "$attempt" -lt "$STOP_ATTEMPTS" ]; do
      sleep "$POLL_INTERVAL_SECONDS"
      attempt=$((attempt + 1))
    done
    if kill -0 "$SERVER_PID" 2>/dev/null; then
      kill -KILL "$SERVER_PID" 2>/dev/null || true
    fi
    wait "$SERVER_PID" 2>/dev/null || true
  fi
  if [ -n "$RUN_DIRECTORY" ] && [ -d "$RUN_DIRECTORY" ]; then
    if [ "$exit_status" -eq 0 ]; then
      rm -rf "$RUN_DIRECTORY" || true
    else
      echo "${SCRIPT_NAME}: logs kept in ${RUN_DIRECTORY}" >&2
    fi
  fi
  exit "$exit_status"
}

get_file_mode() {
  local path="$1"
  if stat -c '%a' "$path" >/dev/null 2>&1; then
    stat -c '%a' "$path"
    return 0
  fi
  stat -f '%Lp' "$path"
}

assert_file_mode() {
  local path="$1"
  local expected_mode="$2"
  local description="$3"
  local actual_mode
  actual_mode="$(get_file_mode "$path")"
  if [ "$actual_mode" != "$expected_mode" ]; then
    fail "${description} mode is ${actual_mode}, expected ${expected_mode}"
  fi
}

compute_sha256() {
  local path="$1"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$path" | awk '{print $1}'
    return 0
  fi
  shasum -a 256 "$path" | awk '{print $1}'
}

get_schema_version() {
  local database_path="$1"
  python3 - "$database_path" "$SCHEMA_VERSION_QUERY" <<'PY'
import sqlite3
import sys

connection = sqlite3.connect(sys.argv[1])
try:
    version = connection.execute(sys.argv[2]).fetchone()[0]
finally:
    connection.close()
print(version)
PY
}

write_config() {
  local config_path="$1"
  local state_directory="$2"
  # The work directory validation rejects characters that break this quoted YAML scalar.
  printf '%s\n%s\nstate_dir: "%s"\n' \
    "$CONFIG_FORMAT_LINE" \
    "$CONFIG_BIND_ADDRESS_LINE" \
    "$state_directory" >"$config_path"
}

get_listening_address() {
  local log_path="$1"
  sed -n "s/^${LISTENING_LOG_PREFIX}//p" "$log_path" | tail -n 1
}

start_server() {
  local binary="$1"
  local config_path="$2"
  local log_path="$3"
  : >"$log_path"
  "$binary" serve --config "$config_path" >"$log_path" 2>&1 &
  SERVER_PID=$!
  local attempt=0
  local address=""
  while [ "$attempt" -lt "$READY_ATTEMPTS" ]; do
    if ! kill -0 "$SERVER_PID" 2>/dev/null; then
      wait "$SERVER_PID" || true
      SERVER_PID=""
      fail "server exited before listening; log: $(cat "$log_path")"
    fi
    address="$(get_listening_address "$log_path")"
    if [ -n "$address" ]; then
      SERVER_URL="http://${address}"
      return 0
    fi
    sleep "$POLL_INTERVAL_SECONDS"
    attempt=$((attempt + 1))
  done
  fail "server did not listen within timeout; log: $(cat "$log_path")"
}

stop_server() {
  local pid="$SERVER_PID"
  if [ -z "$pid" ]; then
    return 0
  fi
  if ! kill -0 "$pid" 2>/dev/null; then
    local early_status=0
    wait "$pid" || early_status=$?
    SERVER_PID=""
    if [ "$early_status" -ne 0 ]; then
      fail "server exited with status ${early_status}"
    fi
    return 0
  fi
  kill -TERM "$pid" 2>/dev/null || true
  local attempt=0
  while kill -0 "$pid" 2>/dev/null; do
    if [ "$attempt" -ge "$STOP_ATTEMPTS" ]; then
      kill -KILL "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
      SERVER_PID=""
      fail "server did not stop after SIGTERM"
    fi
    sleep "$POLL_INTERVAL_SECONDS"
    attempt=$((attempt + 1))
  done
  local status=0
  wait "$pid" || status=$?
  SERVER_PID=""
  if [ "$status" -ne 0 ]; then
    fail "server exited with status ${status} after SIGTERM"
  fi
}

expect_server_failure() {
  local binary="$1"
  local config_path="$2"
  local log_path="$3"
  : >"$log_path"
  "$binary" serve --config "$config_path" >"$log_path" 2>&1 &
  local pid=$!
  local attempt=0
  while kill -0 "$pid" 2>/dev/null; do
    if [ "$attempt" -ge "$READY_ATTEMPTS" ]; then
      kill -KILL "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
      fail "old server stayed running on the migrated schema"
    fi
    sleep "$POLL_INTERVAL_SECONDS"
    attempt=$((attempt + 1))
  done
  local status=0
  wait "$pid" || status=$?
  if [ "$status" -eq 0 ]; then
    fail "old server accepted the migrated schema"
  fi
  if grep -q "$LISTENING_LOG_PREFIX" "$log_path"; then
    fail "old server started listening on the migrated schema"
  fi
  if ! grep -q "$MIGRATION_ERROR_TEXT" "$log_path"; then
    fail "old server error did not mention a migration error; log: $(cat "$log_path")"
  fi
  if ! grep -q "$TOO_HIGH_ERROR_TEXT" "$log_path"; then
    fail "old server error did not mention the schema being too high; log: $(cat "$log_path")"
  fi
}

create_read_token() {
  local admin_token="$1"
  local response_path="$2"
  curl --silent --show-error --fail --max-time "$CURL_MAX_TIME_SECONDS" \
    --request POST \
    --header "${AUTHORIZATION_PREFIX}${admin_token}" \
    --header "$CONTENT_TYPE_JSON" \
    --data "$READ_TOKEN_REQUEST_JSON" \
    "${SERVER_URL}${TOKENS_PATH}" >"$response_path"
  jq -er '.token' "$response_path"
}

get_tokens() {
  local admin_token="$1"
  local output_path="$2"
  curl --silent --show-error --fail --max-time "$CURL_MAX_TIME_SECONDS" \
    --header "${AUTHORIZATION_PREFIX}${admin_token}" \
    "${SERVER_URL}${TOKENS_PATH}" >"$output_path"
}

get_graph() {
  local token="$1"
  local output_path="$2"
  curl --silent --show-error --fail --max-time "$CURL_MAX_TIME_SECONDS" \
    --header "${AUTHORIZATION_PREFIX}${token}" \
    "${SERVER_URL}${GRAPH_PATH}" >"$output_path"
}

get_graph_http_status() {
  local token="$1"
  curl --silent --show-error --max-time "$CURL_MAX_TIME_SECONDS" \
    --output /dev/null \
    --write-out '%{http_code}' \
    --header "${AUTHORIZATION_PREFIX}${token}" \
    "${SERVER_URL}${GRAPH_PATH}"
}

verify_admin_token() {
  local admin_token="$1"
  local output_path="$2"
  get_graph "$admin_token" "$output_path"
  jq -e '.revision' "$output_path" >/dev/null
}

verify_cli_graph() {
  local token_file="$1"
  local output_path="$2"
  "$OTTI_CLI" \
    --server "$SERVER_URL" \
    --token-file "$token_file" \
    --state-dir "$CLI_STATE_DIRECTORY" \
    graph >"$output_path"
  jq -e '.revision' "$output_path" >/dev/null
}

verify_token_absent() {
  local admin_token="$1"
  local token_id="$2"
  local post_upgrade_token="$3"
  local tokens_path="$4"

  get_tokens "$admin_token" "$tokens_path"
  if jq -e --arg id "$token_id" 'any(.[]; .id == $id)' "$tokens_path" >/dev/null; then
    fail "post-upgrade token is still listed after rollback"
  fi
  local status
  status="$(get_graph_http_status "$post_upgrade_token")"
  if [ "$status" != "$HTTP_STATUS_UNAUTHORIZED" ]; then
    fail "post-upgrade token still authenticates after rollback (status ${status})"
  fi
}

validate_arguments() {
  if [ "$#" -ne "$EXPECTED_ARGUMENT_COUNT" ]; then
    usage
    exit 2
  fi
  local old_server="$1"
  local new_server="$2"
  local otti_cli="$3"
  local work_directory="$4"
  [ -x "$old_server" ] || fail "old otti-server binary is not executable: ${old_server}"
  [ -x "$new_server" ] || fail "new otti-server binary is not executable: ${new_server}"
  [ -x "$otti_cli" ] || fail "otti CLI binary is not executable: ${otti_cli}"
  [ -n "$work_directory" ] || fail "work directory must not be empty"
  case "$work_directory" in
    *\"*|*\\*)
      fail "work directory must not contain double quotes or backslashes: ${work_directory}"
      ;;
    *$'\n'*)
      fail "work directory must not contain newlines"
      ;;
  esac
  mkdir -p "$work_directory"
}

prepare_workspace() {
  local work_directory="$1"
  RUN_DIRECTORY="$(mktemp -d "${work_directory}/run.XXXXXX")"
  trap cleanup EXIT
  STATE_DIRECTORY="${RUN_DIRECTORY}/${STATE_DIRECTORY_NAME}"
  CONFIG_PATH="${RUN_DIRECTORY}/${CONFIG_FILE_NAME}"
  BACKUP_PATH="${RUN_DIRECTORY}/${BACKUP_FILE_NAME}"
  DATABASE_PATH="${STATE_DIRECTORY}/${DATABASE_FILE_NAME}"
  ADMIN_TOKEN_PATH="${STATE_DIRECTORY}/${ADMIN_TOKEN_FILE_NAME}"
  PRE_UPGRADE_TOKEN_FILE="${RUN_DIRECTORY}/pre-upgrade-read.token"
  POST_UPGRADE_TOKEN_FILE="${RUN_DIRECTORY}/post-upgrade-read.token"
  CLI_STATE_DIRECTORY="${RUN_DIRECTORY}/${CLI_STATE_DIRECTORY_NAME}"
  mkdir -p "$STATE_DIRECTORY" "$CLI_STATE_DIRECTORY"
  write_config "$CONFIG_PATH" "$STATE_DIRECTORY"
}

run_old_server_setup() {
  start_server "$OLD_SERVER" "$CONFIG_PATH" "${RUN_DIRECTORY}/old-server.log"
  [ -f "$ADMIN_TOKEN_PATH" ] || fail "admin token file was not created"
  assert_file_mode "$ADMIN_TOKEN_PATH" "$PRIVATE_FILE_MODE" "admin token file"
  ADMIN_TOKEN="$(<"$ADMIN_TOKEN_PATH")"
  [ -n "$ADMIN_TOKEN" ] || fail "admin token file is empty"

  create_read_token "$ADMIN_TOKEN" "${RUN_DIRECTORY}/pre-upgrade-token.json" >"$PRE_UPGRADE_TOKEN_FILE"
  chmod "$PRIVATE_FILE_MODE" "$PRE_UPGRADE_TOKEN_FILE"
  verify_cli_graph "$PRE_UPGRADE_TOKEN_FILE" "${RUN_DIRECTORY}/pre-upgrade-graph.json"
  stop_server
}

backup_old_database() {
  "$OLD_SERVER" backup "$BACKUP_PATH" --config "$CONFIG_PATH"
  [ -f "$BACKUP_PATH" ] || fail "backup file was not created"
  local suffix
  for suffix in "${SQLITE_SIDECAR_SUFFIXES[@]}"; do
    if [ -e "${BACKUP_PATH}${suffix}" ]; then
      fail "backup left a ${suffix} sidecar next to the backup file"
    fi
  done
}

run_upgrade() {
  start_server "$NEW_SERVER" "$CONFIG_PATH" "${RUN_DIRECTORY}/new-server.log"
  verify_admin_token "$ADMIN_TOKEN" "${RUN_DIRECTORY}/new-admin-graph.json"
  verify_cli_graph "$PRE_UPGRADE_TOKEN_FILE" "${RUN_DIRECTORY}/new-pre-upgrade-graph.json"

  create_read_token "$ADMIN_TOKEN" "${RUN_DIRECTORY}/post-upgrade-token.json" >"$POST_UPGRADE_TOKEN_FILE"
  chmod "$PRIVATE_FILE_MODE" "$POST_UPGRADE_TOKEN_FILE"
  POST_UPGRADE_TOKEN_ID="$(jq -er '.summary.id' "${RUN_DIRECTORY}/post-upgrade-token.json")"
  verify_cli_graph "$POST_UPGRADE_TOKEN_FILE" "${RUN_DIRECTORY}/new-post-upgrade-graph.json"
  stop_server
}

verify_old_server_refuses_migrated_schema() {
  local database_hash_before
  local database_hash_after
  database_hash_before="$(compute_sha256 "$DATABASE_PATH")"
  expect_server_failure "$OLD_SERVER" "$CONFIG_PATH" "${RUN_DIRECTORY}/migrated-old-server.log"
  database_hash_after="$(compute_sha256 "$DATABASE_PATH")"
  if [ "$database_hash_before" != "$database_hash_after" ]; then
    fail "old server modified the database while rejecting the migrated schema"
  fi
}

run_rollback() {
  local suffix
  for suffix in "" "${SQLITE_SIDECAR_SUFFIXES[@]}"; do
    rm -f "${DATABASE_PATH}${suffix}"
  done
  cp "$BACKUP_PATH" "$DATABASE_PATH"
  [ -f "$ADMIN_TOKEN_PATH" ] || fail "admin token file is missing after rollback"
  assert_file_mode "$ADMIN_TOKEN_PATH" "$PRIVATE_FILE_MODE" "admin token file"

  start_server "$OLD_SERVER" "$CONFIG_PATH" "${RUN_DIRECTORY}/rollback-server.log"
  verify_admin_token "$ADMIN_TOKEN" "${RUN_DIRECTORY}/rollback-admin-graph.json"
  verify_cli_graph "$PRE_UPGRADE_TOKEN_FILE" "${RUN_DIRECTORY}/rollback-pre-upgrade-graph.json"
  verify_token_absent \
    "$ADMIN_TOKEN" \
    "$POST_UPGRADE_TOKEN_ID" \
    "$(<"$POST_UPGRADE_TOKEN_FILE")" \
    "${RUN_DIRECTORY}/rollback-tokens.json"
  stop_server
}

main() {
  validate_arguments "$@"
  OLD_SERVER="$1"
  NEW_SERVER="$2"
  OTTI_CLI="$3"
  prepare_workspace "$4"
  run_old_server_setup
  backup_old_database
  PRE_UPGRADE_SCHEMA_VERSION="$(get_schema_version "$DATABASE_PATH")"
  run_upgrade
  POST_UPGRADE_SCHEMA_VERSION="$(get_schema_version "$DATABASE_PATH")"
  if [ "$POST_UPGRADE_SCHEMA_VERSION" -lt "$PRE_UPGRADE_SCHEMA_VERSION" ]; then
    fail "new server schema version decreased from ${PRE_UPGRADE_SCHEMA_VERSION} to ${POST_UPGRADE_SCHEMA_VERSION}"
  fi
  if [ "$POST_UPGRADE_SCHEMA_VERSION" -gt "$PRE_UPGRADE_SCHEMA_VERSION" ]; then
    verify_old_server_refuses_migrated_schema
  fi
  run_rollback
}

main "$@"
