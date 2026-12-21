import { spawn, spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { download } from "edgedriver";

const root = fileURLToPath(new URL("..", import.meta.url));
let tauriDriver;
let nativeDriver;

export const config = {
  hostname: "127.0.0.1",
  port: 4444,
  specs: ["./*.e2e.js"],
  maxInstances: 1,
  capabilities: [
    {
      "wdio:enforceWebDriverClassic": true,
      "tauri:options": { application: resolve(root, "src-tauri/target/debug/focux.exe") },
    },
  ],
  framework: "mocha",
  mochaOpts: { timeout: 60000 },
  reporters: ["spec"],
  logLevel: "warn",

  // The e2e config gives the build its own identifier and product name, so tests
  // never touch the installed app's config, usage history or autostart entry.
  async onPrepare() {
    const build = spawnSync(
      "npm run tauri build -- --debug --no-bundle --config src-tauri/tauri.e2e.conf.json",
      { cwd: root, stdio: "inherit", shell: true },
    );
    if (build.status !== 0) throw new Error("e2e build failed");
  },

  async beforeSession() {
    // Downloads the msedgedriver matching the installed Edge on first run.
    nativeDriver ??= await download();
    tauriDriver = spawn(
      join(homedir(), ".cargo", "bin", "tauri-driver.exe"),
      ["--native-driver", nativeDriver],
      { stdio: ["ignore", "inherit", "inherit"] },
    );
    tauriDriver.on("error", (error) => {
      console.error("tauri-driver failed to start:", error);
      process.exit(1);
    });
  },

  afterSession() {
    tauriDriver?.kill();
  },
};
