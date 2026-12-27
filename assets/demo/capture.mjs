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
const CHROME = process.env.CHROME || "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const BIND_ADDRESS_PATTERN = /^bind_address:\s*(\S+)/m;
const OTTI_URL = `http://${readFileSync(SERVER_CONFIG_PATH, "utf8").match(BIND_ADDRESS_PATTERN)[1]}`;
const DASHBOARD_URL = `http://${DEMO.dashboard_listen}`;
const CHROME_URL = `http://127.0.0.1:${DEMO.chrome_debugging_port}`;
const ADMIN_TOKEN_PATH = ["otti", "admin.token"];
const REPORTER_ID_LENGTH = 32;
const JSON_EXTENSION = ".json";
const PNG_EXTENSION = ".png";
const SCHEME_SEPARATOR = "-";
const READY_ATTEMPTS = 100;
const READY_INTERVAL_MILLISECONDS = 100;
const BLAST_SETTLE_MILLISECONDS = 1500;

const workDir = mkdtempSync(join(tmpdir(), "otti-demo-"));
const children = [];

try {
  await main(process.argv[2]);
} finally {
  await stopChildren();
  rmSync(workDir, { recursive: true, force: true });
}

async function main(dashboardBinary) {
  if (!dashboardBinary) throw new Error("usage: node assets/demo/capture.mjs <otti-dashboard binary>");
  const adminToken = await startServer();
  await submitReports(adminToken);
  const cliEnvironment = connectCli();
  DEMO.open_changes.forEach((args) => runCli(cliEnvironment, args));
  const terminalText = DEMO.terminal_commands.map((args) => runCli(cliEnvironment, args)).join("\n");
  await startDashboard(dashboardBinary, await createToken(adminToken, { scope: "read", reporter_id: null, ttl_seconds: null }));
  await startChrome();
  for (const scheme of DEMO.color_schemes) await captureScheme(scheme, terminalText);
}

async function startServer() {
  const environment = { ...process.env, XDG_STATE_HOME: join(workDir, "server") };
  startChild(join(OTTI_BIN_DIR, "otti-server"), ["serve", "--config", SERVER_CONFIG_PATH], environment);
  await waitFor(`${OTTI_URL}/v1/meta`);
  return readFileSync(join(workDir, "server", ...ADMIN_TOKEN_PATH), "utf8").trim();
}

async function submitReports(adminToken) {
  for (const file of readdirSync(REPORTS_DIR).filter((name) => name.endsWith(JSON_EXTENSION))) {
    const report = JSON.parse(readFileSync(join(REPORTS_DIR, file), "utf8"));
    const reporterId = getReporterId(basename(file, JSON_EXTENSION));
    const token = await createToken(adminToken, { scope: "collect", reporter_id: reporterId, ttl_seconds: null });
    report.sent_at = new Date().toISOString();
    await postJson("/v1/reports", token, report);
    if (report.ttl_seconds === null) await sendHeartbeat(token, report);
  }
}

// Agent-style reports are alive only once a heartbeat opens their lease.
async function sendHeartbeat(token, report) {
  const heartbeat = { instance_id: report.instance_id, sequence: report.sequence + 1, snapshot_hash: "", sent_at: report.sent_at };
  await postJson("/v1/heartbeat", token, heartbeat);
}

function getReporterId(name) {
  return createHash("sha256").update(name).digest("hex").slice(0, REPORTER_ID_LENGTH);
}

async function createToken(adminToken, request) {
  const response = await postJson("/v1/tokens", adminToken, request);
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

function connectCli() {
  const environment = { ...process.env, XDG_CONFIG_HOME: join(workDir, "cli-config"), XDG_STATE_HOME: join(workDir, "cli-state") };
  const tokenFile = join(workDir, "server", ...ADMIN_TOKEN_PATH);
  spawnSync(join(OTTI_BIN_DIR, "otti"), ["connect", OTTI_URL, "--token-file", tokenFile], { env: environment });
  return environment;
}

/** Runs one otti command and returns it as a terminal transcript. */
function runCli(environment, args) {
  const result = spawnSync(join(OTTI_BIN_DIR, "otti"), args, { env: environment, encoding: "utf8" });
  return `${DEMO.terminal_prompt}${args.map(quoteArgument).join(" ")}\n${result.stdout}${result.stderr}`;
}

function quoteArgument(argument) {
  return argument.includes(" ") ? JSON.stringify(argument) : argument;
}

async function startDashboard(dashboardBinary, readToken) {
  startChild(resolve(dashboardBinary), ["serve"], {
    ...process.env,
    DASHBOARD_LISTEN: DEMO.dashboard_listen,
    DASHBOARD_OTTI_URL: OTTI_URL,
    DASHBOARD_OTTI_READ_TOKEN: readToken,
    DASHBOARD_PROMETHEUS_URL: DEMO.unreachable_observability_url,
    DASHBOARD_GRAFANA_URL: DEMO.unreachable_observability_url,
  });
  await waitFor(`${DASHBOARD_URL}/readyz`);
}

async function startChrome() {
  startChild(CHROME, [
    "--headless=new",
    `--remote-debugging-port=${DEMO.chrome_debugging_port}`,
    `--user-data-dir=${join(workDir, "chrome")}`,
    "--hide-scrollbars",
  ]);
  await waitFor(`${CHROME_URL}/json/version`);
}

async function captureScheme(scheme, terminalText) {
  const page = await openPage(scheme);
  for (const shot of DEMO.dashboard_shots) {
    await page.navigate(`${DASHBOARD_URL}/${shot.view}`);
    if (shot.select) await selectWithBlastRadius(page, shot.select);
    await page.capture(DEMO.graph_selector, getScreenshotPath(shot.file, scheme));
  }
  await page.navigate(pathToFileURL(TERMINAL_PAGE_PATH).href);
  await page.evaluate(`document.querySelector("#output").textContent = ${JSON.stringify(terminalText)}`);
  await page.capture(DEMO.terminal_selector, getScreenshotPath(DEMO.terminal_shot, scheme));
  page.close();
}

async function selectWithBlastRadius(page, nodeId) {
  await page.evaluate(`window.homelab.showNode(${JSON.stringify(nodeId)})`);
  await sleep(DEMO.settle_milliseconds);
  await page.evaluate(`document.querySelector(${JSON.stringify(DEMO.blast_button_selector)}).click()`);
  await sleep(BLAST_SETTLE_MILLISECONDS);
  const active = await page.evaluate(`!!document.querySelector(${JSON.stringify(DEMO.active_blast_selector)})`);
  if (!active) throw new Error(`blast radius did not open for ${nodeId}`);
  // Selecting zooms onto the node; fit again so the whole blast radius shows.
  await page.evaluate(`document.querySelector(${JSON.stringify(DEMO.fit_button_selector)}).click()`);
  await sleep(BLAST_SETTLE_MILLISECONDS);
}

function getScreenshotPath(name, scheme) {
  return join(SCREENSHOTS_DIR, `${name}${SCHEME_SEPARATOR}${scheme}${PNG_EXTENSION}`);
}

/** A Chrome tab driven over the DevTools protocol. */
async function openPage(scheme) {
  const target = await (await fetch(`${CHROME_URL}/json/new`, { method: "PUT" })).json();
  const send = await connectDevTools(target.webSocketDebuggerUrl);
  const { width, height, device_scale_factor } = DEMO.viewport;
  await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: device_scale_factor, mobile: false });
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
  const evaluate = async (expression) =>
    (await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true })).result.value;
  return {
    evaluate,
    navigate: async (url) => { await send("Page.navigate", { url }); await sleep(DEMO.settle_milliseconds); },
    capture: async (selector, path) => {
      const clip = await evaluate(`(({x, y, width, height}) => ({x, y, width, height, scale: 1}))(document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect())`);
      const { data } = await send("Page.captureScreenshot", { format: "png", clip });
      writeFileSync(path, Buffer.from(data, "base64"));
    },
    close: () => send.socket.close(),
  };
}

async function connectDevTools(url) {
  const socket = new WebSocket(url);
  const pending = new Map();
  let nextId = 0;
  socket.onmessage = (message) => {
    const reply = JSON.parse(message.data);
    pending.get(reply.id)?.(reply.result);
    pending.delete(reply.id);
  };
  await new Promise((onOpen) => { socket.onopen = onOpen; });
  const send = (method, params) => new Promise((onReply) => {
    pending.set(++nextId, onReply);
    socket.send(JSON.stringify({ id: nextId, method, params }));
  });
  send.socket = socket;
  return send;
}

function startChild(command, args, environment = process.env) {
  const child = spawn(command, args, { env: environment, stdio: "ignore" });
  child.exited = new Promise((onExit) => child.once("exit", onExit));
  children.push(child);
}

// Chrome keeps writing its profile until it exits, so wait before removing it.
async function stopChildren() {
  children.forEach((child) => child.kill());
  await Promise.all(children.map((child) => child.exited));
}

async function waitFor(url) {
  for (let attempt = 0; attempt < READY_ATTEMPTS; attempt++) {
    const response = await fetch(url).catch(() => null);
    if (response?.ok) return;
    await sleep(READY_INTERVAL_MILLISECONDS);
  }
  throw new Error(`not ready: ${url}`);
}
