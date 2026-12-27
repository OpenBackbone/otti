// Captures the README screenshots from a throwaway Otti server, otti-dashboard
// and headless Chrome, fed with the synthetic reports in ./reports.
// Usage: node assets/demo/capture.mjs <otti-dashboard binary>
// Env: OTTI_BIN_DIR (default target/release), CHROME (default: macOS Chrome).

import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";

const DEMO_DIR = fileURLToPath(new URL(".", import.meta.url));
const REPO_DIR = resolve(DEMO_DIR, "..", "..");
const REPORTS_DIR = join(DEMO_DIR, "reports");
const SERVER_CONFIG_PATH = join(DEMO_DIR, "server.yaml");
const TERMINAL_PAGE_PATH = join(DEMO_DIR, "terminal.html");
const SCREENSHOTS_DIR = join(REPO_DIR, "assets", "screenshots");
const DEMO = JSON.parse(readFileSync(join(DEMO_DIR, "demo.json"), "utf8"));
const OTTI_BIN_DIR = process.env.OTTI_BIN_DIR || join(REPO_DIR, "target", "release");
const OTTI_SERVER_BINARY = join(OTTI_BIN_DIR, "otti-server");
const OTTI_CLI_BINARY = join(OTTI_BIN_DIR, "otti");
const CHROME_BINARY = process.env.CHROME || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const BIND_ADDRESS_PATTERN = /^bind_address:\s*(\S+)/m;
const OTTI_URL = `http://${readFileSync(SERVER_CONFIG_PATH, "utf8").match(BIND_ADDRESS_PATTERN)[1]}`;
const DASHBOARD_URL = `http://${DEMO.dashboard_listen}`;
const CHROME_URL = `http://127.0.0.1:${DEMO.chrome_debugging_port}`;
const OTTI_META_PATH = "/v1/meta";
const OTTI_TOKENS_PATH = "/v1/tokens";
const OTTI_REPORTS_PATH = "/v1/reports";
const OTTI_HEARTBEAT_PATH = "/v1/heartbeat";
const DASHBOARD_READY_PATH = "/readyz";
const CHROME_VERSION_PATH = "/json/version";
const CHROME_NEW_TAB_PATH = "/json/new";
const CHROME_ARGUMENTS = ["--headless=new", "--hide-scrollbars", `--remote-debugging-port=${DEMO.chrome_debugging_port}`];
const CHROME_PROFILE_FLAG = "--user-data-dir=";
const SERVER_STATE_DIR = "server";
const ADMIN_TOKEN_PATH = ["otti", "admin.token"];
const REPORTER_ID_HASH = "sha256";
const REPORTER_ID_LENGTH = 32;
const JSON_EXTENSION = ".json";
const PNG_EXTENSION = ".png";
const SCHEME_SEPARATOR = "-";
const POLL_INTERVAL_MILLISECONDS = 100;
const PAGE_LOADED_EXPRESSION = "document.readyState === 'complete'";
const TERMINAL_OUTPUT_SELECTOR = "#output";
const USAGE = "usage: node assets/demo/capture.mjs <otti-dashboard binary>";

const workDir = mkdtempSync(join(tmpdir(), "otti-demo-"));
const children = [];

async function main(dashboardBinary) {
  if (!dashboardBinary) throw new Error(USAGE);
  const adminToken = await startServer();
  await submitReports(adminToken);
  connectCli();
  DEMO.open_changes.forEach(runExpectedCli);
  const terminalText = DEMO.terminal_commands.map(runExpectedCli).join("\n");
  const readToken = await createToken(adminToken, { scope: "read", reporter_id: null, ttl_seconds: null });
  await startDashboard(dashboardBinary, readToken);
  await startChrome();
  for (const scheme of DEMO.color_schemes) await captureScheme(scheme, terminalText);
}

// Children never inherit the caller's environment, so a real Otti server,
// token or config set in OTTI_* or DASHBOARD_* variables can't leak in.
function buildEnvironment(variables) {
  return { PATH: process.env.PATH, HOME: workDir, ...variables };
}

async function startServer() {
  const stateHome = join(workDir, SERVER_STATE_DIR);
  const server = startChild(OTTI_SERVER_BINARY, ["serve", "--config", SERVER_CONFIG_PATH], { XDG_STATE_HOME: stateHome });
  await waitForUrl(`${OTTI_URL}${OTTI_META_PATH}`, server);
  return readFileSync(getAdminTokenPath(), "utf8").trim();
}

function getAdminTokenPath() {
  return join(workDir, SERVER_STATE_DIR, ...ADMIN_TOKEN_PATH);
}

async function submitReports(adminToken) {
  for (const file of readdirSync(REPORTS_DIR).filter((name) => name.endsWith(JSON_EXTENSION))) {
    const report = JSON.parse(readFileSync(join(REPORTS_DIR, file), "utf8"));
    const reporterId = getReporterId(basename(file, JSON_EXTENSION));
    const token = await createToken(adminToken, { scope: "collect", reporter_id: reporterId, ttl_seconds: null });
    report.sent_at = new Date().toISOString();
    await postJson(OTTI_REPORTS_PATH, token, report);
    if (report.ttl_seconds === null) await sendHeartbeat(token, report);
  }
}

// Agent-style reports are alive only once a heartbeat opens their lease.
async function sendHeartbeat(token, report) {
  const heartbeat = { instance_id: report.instance_id, sequence: report.sequence + 1, snapshot_hash: "", sent_at: report.sent_at };
  await postJson(OTTI_HEARTBEAT_PATH, token, heartbeat);
}

function getReporterId(name) {
  return createHash(REPORTER_ID_HASH).update(name).digest("hex").slice(0, REPORTER_ID_LENGTH);
}

async function createToken(adminToken, request) {
  const response = await postJson(OTTI_TOKENS_PATH, adminToken, request);
  return (await response.json()).token;
}

async function postJson(path, token, body) {
  const response = await fetch(`${OTTI_URL}${path}`, {
    method: "POST",
    headers: { authorization: `Bearer ${token}`, "content-type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!response.ok) throw new Error(`${path}: ${response.status} ${await response.text()}`);
  return response;
}

function getCliEnvironment() {
  return buildEnvironment({ XDG_CONFIG_HOME: join(workDir, "cli-config"), XDG_STATE_HOME: join(workDir, "cli-state") });
}

function connectCli() {
  runExpectedCli({ args: ["connect", OTTI_URL, "--token-file", getAdminTokenPath()], exit_code: 0 });
}

/** Runs one otti command, checks its exit code and returns it as a terminal transcript. */
function runExpectedCli({ args, exit_code }) {
  const result = spawnSync(OTTI_CLI_BINARY, args, { env: getCliEnvironment(), encoding: "utf8" });
  if (result.error) throw result.error;
  if (result.status !== exit_code) {
    throw new Error(`otti ${args.join(" ")}: exit ${result.status}, expected ${exit_code}\n${result.stderr}`);
  }
  return `${DEMO.terminal_prompt}${args.map(quoteArgument).join(" ")}\n${result.stdout}${result.stderr}`;
}

function quoteArgument(argument) {
  return argument.includes(" ") ? JSON.stringify(argument) : argument;
}

async function startDashboard(dashboardBinary, readToken) {
  const dashboard = startChild(resolve(dashboardBinary), ["serve"], {
    DASHBOARD_LISTEN: DEMO.dashboard_listen,
    DASHBOARD_OTTI_URL: OTTI_URL,
    DASHBOARD_OTTI_READ_TOKEN: readToken,
    DASHBOARD_PROMETHEUS_URL: DEMO.unreachable_observability_url,
    DASHBOARD_GRAFANA_URL: DEMO.unreachable_observability_url,
  });
  await waitForUrl(`${DASHBOARD_URL}${DASHBOARD_READY_PATH}`, dashboard);
}

async function startChrome() {
  const chrome = startChild(CHROME_BINARY, [...CHROME_ARGUMENTS, `${CHROME_PROFILE_FLAG}${join(workDir, "chrome")}`], {});
  await waitForUrl(`${CHROME_URL}${CHROME_VERSION_PATH}`, chrome);
}

async function captureScheme(scheme, terminalText) {
  const page = await DevToolsPage.open(scheme);
  try {
    for (const shot of DEMO.dashboard_shots) await captureDashboardShot(page, shot, scheme);
    await page.navigate(pathToFileURL(TERMINAL_PAGE_PATH).href, PAGE_LOADED_EXPRESSION);
    await page.evaluate(`document.querySelector(${JSON.stringify(TERMINAL_OUTPUT_SELECTOR)}).textContent = ${JSON.stringify(terminalText)}`);
    await page.capture(DEMO.terminal_selector, getScreenshotPath(DEMO.terminal_shot, scheme));
  } finally {
    page.close();
  }
}

async function captureDashboardShot(page, shot, scheme) {
  await page.navigate(`${DASHBOARD_URL}/${shot.view}`, DEMO.dashboard_ready_expression);
  if (shot.select) await selectWithBlastRadius(page, shot.select);
  await page.capture(DEMO.graph_selector, getScreenshotPath(shot.file, scheme));
}

async function selectWithBlastRadius(page, nodeId) {
  await page.evaluate(`window.homelab.showNode(${JSON.stringify(nodeId)})`);
  await page.waitFor(`!!document.querySelector(${JSON.stringify(DEMO.blast_button_selector)})`);
  await page.evaluate(`document.querySelector(${JSON.stringify(DEMO.blast_button_selector)}).click()`);
  await page.waitFor(DEMO.blast_ready_expression);
  // Selecting zooms onto the node; fit again so the whole blast radius shows.
  await page.evaluate(`document.querySelector(${JSON.stringify(DEMO.fit_button_selector)}).click()`);
  await sleep(DEMO.animation_settle_milliseconds);
}

function getScreenshotPath(name, scheme) {
  return join(SCREENSHOTS_DIR, `${name}${SCHEME_SEPARATOR}${scheme}${PNG_EXTENSION}`);
}

/** A Chrome tab driven over the DevTools protocol. */
class DevToolsPage {
  static async open(scheme) {
    const response = await fetch(`${CHROME_URL}${CHROME_NEW_TAB_PATH}`, { method: "PUT" });
    const page = new DevToolsPage(new WebSocket((await response.json()).webSocketDebuggerUrl));
    await page.connected;
    const { width, height, device_scale_factor } = DEMO.viewport;
    await page.send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: device_scale_factor, mobile: false });
    await page.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    return page;
  }

  constructor(socket) {
    this.socket = socket;
    this.pending = new Map();
    this.nextId = 0;
    this.connected = new Promise((onOpen, onError) => {
      socket.onopen = onOpen;
      socket.onerror = () => onError(new Error("DevTools connection failed"));
    });
    socket.onmessage = (message) => this.handleReply(JSON.parse(message.data));
    socket.onclose = () => this.rejectPending(new Error("DevTools connection closed"));
  }

  handleReply(reply) {
    const request = this.pending.get(reply.id);
    if (!request) return;
    this.pending.delete(reply.id);
    clearTimeout(request.timer);
    if (reply.error) return request.reject(new Error(`${request.method}: ${reply.error.message}`));
    request.resolve(reply.result);
  }

  rejectPending(error) {
    this.pending.forEach((request) => { clearTimeout(request.timer); request.reject(error); });
    this.pending.clear();
  }

  send(method, params) {
    const id = ++this.nextId;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => this.handleReply({ id, error: { message: "timed out" } }), DEMO.ready_timeout_milliseconds);
      this.pending.set(id, { method, resolve, reject, timer });
      this.socket.send(JSON.stringify({ id, method, params }));
    });
  }

  async evaluate(expression) {
    const result = await this.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (result.exceptionDetails) throw new Error(`${expression}: ${result.exceptionDetails.text}`);
    return result.result.value;
  }

  async waitFor(expression) {
    const deadline = Date.now() + DEMO.ready_timeout_milliseconds;
    while (Date.now() < deadline) {
      if (await this.evaluate(expression)) return;
      await sleep(POLL_INTERVAL_MILLISECONDS);
    }
    throw new Error(`not ready: ${expression}`);
  }

  async navigate(url, readyExpression) {
    await this.send("Page.navigate", { url });
    await this.waitFor(readyExpression);
    await sleep(DEMO.animation_settle_milliseconds);
  }

  async capture(selector, path) {
    const clip = await this.evaluate(
      `(({x, y, width, height}) => ({x, y, width, height, scale: 1}))(document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect())`,
    );
    const { data } = await this.send("Page.captureScreenshot", { format: "png", clip });
    writeFileSync(path, Buffer.from(data, "base64"));
  }

  close() {
    this.socket.close();
  }
}

/** Starts a background process with an isolated environment and records it for cleanup. */
function startChild(command, args, variables) {
  const child = spawn(command, args, { env: buildEnvironment(variables), stdio: "ignore" });
  child.exited = new Promise((onDone) => {
    child.once("exit", onDone);
    child.once("error", (error) => { child.failure = error; onDone(); });
  });
  children.push(child);
  return child;
}

// Chrome keeps writing its profile until it exits, so wait before removing it.
async function stopChildren() {
  children.forEach((child) => child.kill());
  await Promise.all(children.map((child) => child.exited));
}

async function waitForUrl(url, child) {
  const deadline = Date.now() + DEMO.ready_timeout_milliseconds;
  while (Date.now() < deadline) {
    if (child.failure) throw child.failure;
    if (child.exitCode !== null) throw new Error(`${child.spawnfile} exited with ${child.exitCode}`);
    const response = await fetch(url).catch(() => null);
    if (response?.ok) return;
    await sleep(POLL_INTERVAL_MILLISECONDS);
  }
  throw new Error(`not ready: ${url}`);
}

// Runs last: top-level await would otherwise reach DevToolsPage before its declaration.
try {
  await main(process.argv[2]);
} finally {
  await stopChildren();
  rmSync(workDir, { recursive: true, force: true });
}
