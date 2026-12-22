import { execFileSync, spawn, spawnSync } from "node:child_process";
import { connect } from "node:net";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { download } from "edgedriver";
import { SevereServiceError } from "webdriverio";

const root = fileURLToPath(new URL("..", import.meta.url));
const port = 4444;
let tauriDriver;

// The app runs on the WebView2 runtime, whose version can differ from the Edge browser's.
function webView2Version() {
  const client = "Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
  const keys = [
    `HKLM\\SOFTWARE\\WOW6432Node\\${client}`,
    `HKLM\\SOFTWARE\\${client}`,
    `HKCU\\Software\\${client}`,
  ];
  for (const key of keys) {
    try {
      const out = execFileSync("reg", ["query", key, "/v", "pv"], { stdio: "pipe" }).toString();
      const version = out.match(/pv\s+REG_SZ\s+([\d.]+)/)?.[1];
      if (version) return version;
    } catch {
      // Key absent: the runtime is registered under one of the others.
    }
  }
  throw new Error("WebView2 runtime version not found in the registry");
}

async function waitForPort() {
  for (let attempt = 0; attempt < 50; attempt++) {
    const open = await new Promise((done) => {
      const socket = connect(port, "127.0.0.1")
        .on("connect", () => done(true))
        .on("error", () => done(false));
      socket.on("close", () => socket.destroy()).end();
    });
    if (open) return;
    await sleep(100);
  }
  throw new Error(`tauri-driver is not listening on port ${port}`);
}

export const config = {
  hostname: "127.0.0.1",
  port,
  specs: ["./*.e2e.js"],
  maxInstances: 1,
  capabilities: [
    {
      "wdio:enforceWebDriverClassic": true,
      "tauri:options": {
        application: resolve(root, "src-tauri/target/debug/focux.exe"),
        // Set in CI, where policy fixes the folder: the driver must watch the same one.
        ...(process.env.E2E_WEBVIEW_DATA && {
          webviewOptions: { userDataFolder: process.env.E2E_WEBVIEW_DATA },
        }),
      },
    },
  ],
  framework: "mocha",
  mochaOpts: { timeout: 60000 },
  reporters: ["spec"],
  logLevel: "warn",

  // The e2e config gives the build its own identifier and product name, so tests
  // never touch the installed app's config, usage history or autostart entry.
  onPrepare() {
    const build = spawnSync(
      "npm run tauri build -- --debug --no-bundle --config src-tauri/tauri.e2e.conf.json",
      { cwd: root, stdio: "inherit", shell: true },
    );
    // Only SevereServiceError aborts the run; otherwise a stale focux.exe would be tested.
    if (build.status !== 0) throw new SevereServiceError("e2e build failed");
  },

  async beforeSession() {
    const version = webView2Version();
    // One cache folder per version: download() reuses whatever driver a folder already holds.
    const nativeDriver = await download(version, join(tmpdir(), `msedgedriver-${version}`));
    tauriDriver = spawn(
      join(homedir(), ".cargo", "bin", "tauri-driver.exe"),
      ["--port", String(port), "--native-driver", nativeDriver],
      { stdio: ["ignore", "inherit", "inherit"] },
    );
    tauriDriver.on("error", (error) => {
      console.error("tauri-driver failed to start:", error);
      process.exit(1);
    });
    tauriDriver.on("exit", (code) => {
      // afterSession kills it, which reports no exit code.
      if (code) {
        console.error(`tauri-driver exited with code ${code}`);
        process.exit(1);
      }
    });
    await waitForPort();
  },

  afterSession() {
    tauriDriver?.kill();
  },
};
