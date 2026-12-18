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
ADMIN_TOKEN_MODE="600"
TOKEN_FILE_MODE="600"

LISTENING_LOG_PREFIX="otti-server listening on "
GRAPH_PATH="/v1/graph"
TOKENS_PATH="/v1/tokens"
READ_TOKEN_REQUEST_JSON='{"scope":"read"}'
CONTENT_TYPE_JSON="Content-Type: application/json"
AUTHORIZATION_PREFIX="Authorization: Bearer "
CURL_MAX_TIME_SECONDS="5"

MIGRATION_ERROR_TEXT="migration error"
TOO_HIGH_ERROR_TEXT="too high"
HTTP_STATUS_UNAUTHORIZED="401"

READY_ATTEMPTS=100
STOP_ATTEMPTS=100
POLL_INTERVAL_SECONDS="0.1"

SERVER_PID=""
RUN_DIRECTORY=""
SERVER_URL=""
OTTI_CLI=""
CLI_STATE_DIRECTORY=""

usage() {
  echo "usage: $0 <old-otti-server> <new-otti-server> <otti-cli> <work-dir>" >&2
}

fail() {
  echo "${SCRIPT_NAME}: $*" >&2
  exit 1
}

cleanup() {
  if [ -n "$SERVER_PID" ] && kill -0 "$SERVER_PID" 2>/dev/null; then
    kill -TERM "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
  if [ -n "$RUN_DIRECTORY" ] && [ -d "$RUN_DIRECTORY" ]; then
    rm -rf "$RUN_DIRECTORY"
  fi
}

get_file_mode() {
  local path="$1"
  if stat -c '%a' "$path" >/dev/null 2>&1; then
    stat -c '%a' "$path"
    return 0
  fi
  stat -f '%Lp' "$path"
}

compute_sha256() {
  local path="$1"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$path" | awk '{print $1}'
    return 0
  fi
  shasum -a 256 "$path" | awk '{print $1}'
}

write_config() {
  local config_path="$1"
  local state_directory="$2"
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
  mkdir -p "$work_directory"
}

main() {
  validate_arguments "$@"
  local old_server="$1"
  local new_server="$2"
  local work_directory="$4"

  OTTI_CLI="$3"
  RUN_DIRECTORY="$(mktemp -d "${work_directory}/run.XXXXXX")"
  trap cleanup EXIT

  local state_directory="${RUN_DIRECTORY}/${STATE_DIRECTORY_NAME}"
  local config_path="${RUN_DIRECTORY}/${CONFIG_FILE_NAME}"
  local backup_path="${RUN_DIRECTORY}/${BACKUP_FILE_NAME}"
  local database_path="${state_directory}/${DATABASE_FILE_NAME}"
  local admin_token_path="${state_directory}/${ADMIN_TOKEN_FILE_NAME}"
  local pre_upgrade_token_file="${RUN_DIRECTORY}/pre-upgrade-read.token"
  local post_upgrade_token_file="${RUN_DIRECTORY}/post-upgrade-read.token"
  CLI_STATE_DIRECTORY="${RUN_DIRECTORY}/${CLI_STATE_DIRECTORY_NAME}"

  mkdir -p "$state_directory" "$CLI_STATE_DIRECTORY"
  write_config "$config_path" "$state_directory"

  start_server "$old_server" "$config_path" "${RUN_DIRECTORY}/old-server.log"
  [ -f "$admin_token_path" ] || fail "admin token file was not created"
  local admin_token_mode
  admin_token_mode="$(get_file_mode "$admin_token_path")"
  if [ "$admin_token_mode" != "$ADMIN_TOKEN_MODE" ]; then
    fail "admin token file mode is ${admin_token_mode}, expected ${ADMIN_TOKEN_MODE}"
  fi
  local admin_token
  admin_token="$(<"$admin_token_path")"
  [ -n "$admin_token" ] || fail "admin token file is empty"

  create_read_token "$admin_token" "${RUN_DIRECTORY}/pre-upgrade-token.json" >"$pre_upgrade_token_file"
  chmod "$TOKEN_FILE_MODE" "$pre_upgrade_token_file"
  verify_cli_graph "$pre_upgrade_token_file" "${RUN_DIRECTORY}/pre-upgrade-graph.json"
  stop_server

  "$old_server" backup "$backup_path" --config "$config_path"
  [ -f "$backup_path" ] || fail "backup file was not created"
  local suffix
  for suffix in "${SQLITE_SIDECAR_SUFFIXES[@]}"; do
    if [ -e "${backup_path}${suffix}" ]; then
      fail "backup left a ${suffix} sidecar next to the backup file"
    fi
  done

  start_server "$new_server" "$config_path" "${RUN_DIRECTORY}/new-server.log"
  verify_admin_token "$admin_token" "${RUN_DIRECTORY}/new-admin-graph.json"
  verify_cli_graph "$pre_upgrade_token_file" "${RUN_DIRECTORY}/new-pre-upgrade-graph.json"

  create_read_token "$admin_token" "${RUN_DIRECTORY}/post-upgrade-token.json" >"$post_upgrade_token_file"
  chmod "$TOKEN_FILE_MODE" "$post_upgrade_token_file"
  local post_upgrade_token_id
  post_upgrade_token_id="$(jq -er '.summary.id' "${RUN_DIRECTORY}/post-upgrade-token.json")"
  verify_cli_graph "$post_upgrade_token_file" "${RUN_DIRECTORY}/new-post-upgrade-graph.json"
  stop_server

  local database_hash_before
  local database_hash_after
  database_hash_before="$(compute_sha256 "$database_path")"
  expect_server_failure "$old_server" "$config_path" "${RUN_DIRECTORY}/migrated-old-server.log"
  database_hash_after="$(compute_sha256 "$database_path")"
  if [ "$database_hash_before" != "$database_hash_after" ]; then
    fail "old server modified the database while rejecting the migrated schema"
  fi

  for suffix in "" "${SQLITE_SIDECAR_SUFFIXES[@]}"; do
    rm -f "${database_path}${suffix}"
  done
  cp "$backup_path" "$database_path"
  [ -f "$admin_token_path" ] || fail "admin token file is missing after rollback"
  admin_token_mode="$(get_file_mode "$admin_token_path")"
  if [ "$admin_token_mode" != "$ADMIN_TOKEN_MODE" ]; then
    fail "admin token file mode changed to ${admin_token_mode} after rollback"
  fi

  start_server "$old_server" "$config_path" "${RUN_DIRECTORY}/rollback-server.log"
  verify_admin_token "$admin_token" "${RUN_DIRECTORY}/rollback-admin-graph.json"
  verify_cli_graph "$pre_upgrade_token_file" "${RUN_DIRECTORY}/rollback-pre-upgrade-graph.json"
  verify_token_absent \
    "$admin_token" \
    "$post_upgrade_token_id" \
    "$(<"$post_upgrade_token_file")" \
    "${RUN_DIRECTORY}/rollback-tokens.json"
  stop_server
}

main "$@"
