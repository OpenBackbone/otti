# README screenshots

The screenshots in `assets/screenshots/` come from a synthetic homelab: every
name, serial and route here is made up. Re-capture them after a UI or output
change.

| File | Holds |
| --- | --- |
| `reports/*.json` | One `POST /v1/reports` body per reporter; the file name seeds its reporter ID |
| `server.yaml` | Throwaway `otti-server` config with day-long leases |
| `demo.json` | Ports, viewport, the change to open, the terminal commands and the shots to take |
| `terminal.html` | Frame for the terminal screenshot |
| `capture.mjs` | Runs it all and writes the PNGs |

## Capture

Needs Node 22 or later, Google Chrome and an
[otti-dashboard](https://github.com/OpenBackbone/otti-dashboard) build.

```sh
cargo build --release -p otti-server -p otti-cli
node assets/demo/capture.mjs <path to otti-dashboard binary>
```

`OTTI_BIN_DIR` overrides the `target/release` binaries and `CHROME` the Chrome
path (default: macOS). The script starts the server, dashboard and headless
Chrome on local ports from `server.yaml` and `demo.json`, captures a light and
a dark version of each shot, and removes its temporary state on exit. The
processes it starts never inherit your environment, so an `OTTI_*` setting
pointing at a real server is ignored. Each `otti` command must exit with the
code `demo.json` expects (the conflicting change must fail with 3), or the
capture stops.
