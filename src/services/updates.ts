// When to look for updates and what to say about them. Checking and downloading happen in Rust.
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { showToast } from "../utils/html";
import { checkUpdate, installUpdate } from "./commands";
import { loadConfig } from "./config";
import { t } from "./i18n";

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;
const TOAST_MS = 5000;

let ready: string | null = null;
let announced: string | null = null;
let nextCheckAt = 0;
let running: Promise<void> | undefined;
let onChecked = () => {};

export const isUpdateReady = () => ready !== null;

/** Settings, to keep its button right when a check it did not start ends. Replaces the one set before. */
export function whenChecked(callback: () => void) {
  onChecked = callback;
}

/** Resolves when the check, and the download if there is one, has ended. */
export function checkForUpdate(): Promise<void> {
  running ??= (async () => {
    // Stays if the check fails: a release that cannot be downloaded must not be fetched on every focus.
    nextCheckAt = Date.now() + HOUR;
    try {
      ready = await checkUpdate();
      nextCheckAt = Date.now() + DAY;
    } finally {
      running = undefined;
      onChecked();
    }
  })();
  return running;
}

/** Says once per version that it is ready, when the window is open to show it. */
export async function announceUpdate() {
  if (!ready || announced === ready) return;
  const appWindow = getCurrentWindow();
  // A minimized window counts as visible.
  const isOpen = (await appWindow.isVisible()) && !(await appWindow.isMinimized());
  if (!isOpen || announced === ready) return;
  announced = ready;
  showToast(t("updates.ready").replace("{version}", ready), "success", TOAST_MS);
}

/** For startup and every time the window gets the focus. A timer would stand still while the PC sleeps. */
export async function autoUpdate() {
  if (loadConfig().advanced.autoUpdate && Date.now() >= nextCheckAt) {
    try {
      await checkForUpdate();
    } catch (error) {
      console.warn("Update check failed:", error);
    }
  }
  await announceUpdate();
}

export async function restartToUpdate() {
  try {
    await installUpdate();
  } catch (error) {
    console.error("Failed to update:", error);
    showToast(t("updates.installFailed"), "error");
  }
}

export function listenForFailedUpdate() {
  void listen("update-failed", () => {
    announced = ready; // or it would replace this message
    showToast(t("updates.installFailed"), "error");
  });
}
