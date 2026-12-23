// @vitest-environment jsdom
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { invoke, isMinimized, isVisible, listen, mockBackend, onFocusChanged } from "./setup";

const DAY = 24 * 60 * 60 * 1000;
const backend: Record<string, unknown> = {
  fetch_apps: [],
  get_launch_with_windows_cmd: false,
  set_launch_with_windows_cmd: false,
  check_update_cmd: null,
};

const el = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
const flush = () => vi.advanceTimersByTimeAsync(50);
const toast = () => el("app-toast")?.textContent;
const count = (cmd: string) => invoke.mock.calls.filter(([c]) => c === cmd).length;

// Each test starts the app anew: what is ready and when it was last checked live as long as the app.
async function start(handlers: Record<string, unknown> = {}, config: object = {}) {
  mockBackend({ ...backend, load_config_json_cmd: JSON.stringify(config), ...handlers });
  const { navigateTo } = await import("../main");
  await flush();
  return navigateTo;
}
const focus = async () => {
  onFocusChanged.mock.calls.at(-1)![0]({ payload: true });
  await flush();
};
async function openSettings(navigateTo: (view: "settings") => void) {
  navigateTo("settings");
  await flush();
}
async function click(id: string) {
  el(id).click();
  await flush();
}

beforeEach(() => {
  vi.resetModules();
  vi.useFakeTimers();
  onFocusChanged.mockClear();
  listen.mockClear();
  isVisible.mockResolvedValue(true);
  isMinimized.mockResolvedValue(false);
  localStorage.clear();
  document.body.innerHTML = '<div id="app-container"></div>';
});

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

test("startup checks and says when an update is ready", async () => {
  await start({ check_update_cmd: "0.6.0" });
  expect(count("check_update_cmd")).toBe(1);
  expect(toast()).toBe("Focux 0.6.0 is ready. Restart to update.");
  expect(count("install_update_cmd")).toBe(0);
  await vi.advanceTimersByTimeAsync(4000);
  expect(toast()).toBeDefined();
  await vi.advanceTimersByTimeAsync(2000);
  expect(toast()).toBeUndefined();
});

test("a hidden window waits with the message until it opens, and shows it once", async () => {
  isVisible.mockResolvedValue(false);
  await start({ check_update_cmd: "0.6.0" });
  expect(toast()).toBeUndefined();
  isVisible.mockResolvedValue(true);
  await focus();
  expect(toast()).toBe("Focux 0.6.0 is ready. Restart to update.");
  el("app-toast").remove();
  await focus();
  expect(toast()).toBeUndefined();
});

test("the next check comes on the first focus a day later", async () => {
  await start();
  await focus();
  await vi.advanceTimersByTimeAsync(DAY - 1000);
  await focus();
  expect(count("check_update_cmd")).toBe(1);
  await vi.advanceTimersByTimeAsync(1000);
  expect(count("check_update_cmd")).toBe(1);
  await focus();
  expect(count("check_update_cmd")).toBe(2);
});

test("a newer version that comes out after a download replaces it and is announced once", async () => {
  await start({ check_update_cmd: "0.6.0" });
  el("app-toast").remove();
  mockBackend({ ...backend, check_update_cmd: "0.6.0" });
  await vi.advanceTimersByTimeAsync(DAY);
  await focus();
  expect(count("check_update_cmd")).toBe(1);
  expect(toast()).toBeUndefined(); // still the same version
  mockBackend({ ...backend, check_update_cmd: "0.7.0" });
  await vi.advanceTimersByTimeAsync(DAY);
  await focus();
  expect(toast()).toBe("Focux 0.7.0 is ready. Restart to update.");
  el("app-toast").remove();
  await focus();
  expect(toast()).toBeUndefined();
});

test("a failed check keeps the update that is ready, a withdrawn release drops it", async () => {
  vi.spyOn(console, "warn").mockImplementation(() => {});
  await openSettings(await start({ check_update_cmd: "0.6.0" }));
  mockBackend({ ...backend, check_update_cmd: new Error("offline") });
  await vi.advanceTimersByTimeAsync(DAY);
  await focus();
  expect(el("update-btn").textContent).toBe("Restart to update");
  mockBackend({ ...backend, check_update_cmd: null });
  await vi.advanceTimersByTimeAsync(DAY);
  await focus();
  expect(el("update-btn").textContent).toBe("Check for updates");
});

test("a minimized window keeps the message for later", async () => {
  isMinimized.mockResolvedValue(true);
  await start({ check_update_cmd: "0.6.0" });
  expect(toast()).toBeUndefined();
  isMinimized.mockResolvedValue(false);
  await focus();
  expect(toast()).toBe("Focux 0.6.0 is ready. Restart to update.");
});

test("a focus before the config is loaded does not check: it could be set to Manual", async () => {
  let load = (_: string) => {};
  const load_config_json_cmd = new Promise<string>((r) => (load = r));
  await start({ load_config_json_cmd });
  await focus();
  expect(count("check_update_cmd")).toBe(0);
  load('{"advanced":{"autoUpdate":false}}');
  await flush();
  await focus();
  expect(count("check_update_cmd")).toBe(0);
});

test("a failed automatic check is silent and waits an hour before the next one", async () => {
  vi.spyOn(console, "warn").mockImplementation(() => {});
  await start({ check_update_cmd: new Error("offline") });
  expect(toast()).toBeUndefined();
  await focus();
  expect(count("check_update_cmd")).toBe(1);
  await vi.advanceTimersByTimeAsync(60 * 60 * 1000);
  await focus();
  expect(count("check_update_cmd")).toBe(2);
});

test("focus during a running check does not start another", async () => {
  await start({ check_update_cmd: new Promise(() => {}) });
  await focus();
  await focus();
  expect(count("check_update_cmd")).toBe(1);
});

test("Manual never checks by itself", async () => {
  await start({ check_update_cmd: "0.6.0" }, { advanced: { autoUpdate: false } });
  await focus();
  await vi.advanceTimersByTimeAsync(2 * DAY);
  await focus();
  expect(count("check_update_cmd")).toBe(0);
});

test("the setting is saved, and switching to Automatic checks at once", async () => {
  const navigateTo = await start({}, { advanced: { autoUpdate: false } });
  await openSettings(navigateTo);
  const select = el<HTMLSelectElement>("auto-update");
  expect(select.value).toBe("manual");
  select.value = "auto";
  select.dispatchEvent(new Event("change"));
  await flush();
  const saved = invoke.mock.calls.filter(([c]) => c === "save_config_json_cmd").at(-1)![1];
  expect(JSON.parse(saved.configJson).advanced.autoUpdate).toBe(true);
  expect(count("check_update_cmd")).toBe(1);
});

test("Check for updates: nothing new", async () => {
  await openSettings(await start({}, { advanced: { autoUpdate: false } }));
  await click("update-btn");
  expect(toast()).toBe("Focux is up to date");
  expect(el("update-btn").textContent).toBe("Check for updates");
});

test("Check for updates: shows that it runs, and a second press does not ask again", async () => {
  let answer = (_: string | null) => {};
  const check_update_cmd = new Promise<string | null>((r) => (answer = r));
  await openSettings(await start({ check_update_cmd }, { advanced: { autoUpdate: false } }));
  await click("update-btn");
  expect(el("update-btn").textContent).toBe("Checking…");
  await click("update-btn");
  expect(count("check_update_cmd")).toBe(1);
  answer("0.6.0");
  await flush();
  expect(el("update-btn").textContent).toBe("Restart to update");
  expect(toast()).toBe("Focux 0.6.0 is ready. Restart to update.");
  await vi.advanceTimersByTimeAsync(1000);
  await click("update-btn");
  expect(count("install_update_cmd")).toBe(1);
});

test("the button offers the restart when an automatic check ends, but not to a press already on its way", async () => {
  let answer = (_: string | null) => {};
  const check_update_cmd = new Promise<string | null>((r) => (answer = r));
  await openSettings(await start({ check_update_cmd }));
  answer("0.6.0"); // the automatic check ends while Settings is open
  await flush();
  expect(el("update-btn").textContent).toBe("Restart to update");
  await click("update-btn");
  expect(count("install_update_cmd")).toBe(0);
  await vi.advanceTimersByTimeAsync(1000);
  await click("update-btn");
  expect(count("install_update_cmd")).toBe(1);
});

test("a clock that is set back does not block the restart", async () => {
  await openSettings(await start({}, { advanced: { autoUpdate: false } }));
  mockBackend({ ...backend, check_update_cmd: "0.6.0" });
  await click("update-btn");
  vi.setSystemTime(Date.now() - DAY);
  await vi.advanceTimersByTimeAsync(1000);
  await click("update-btn");
  expect(count("install_update_cmd")).toBe(1);
});

test("a double-click or a held Enter on Check for updates does not restart Focux", async () => {
  let answer = (_: string | null) => {};
  const check_update_cmd = new Promise<string | null>((r) => (answer = r));
  await openSettings(await start({ check_update_cmd }, { advanced: { autoUpdate: false } }));
  await click("update-btn");
  answer("0.6.0");
  await flush();
  expect(el("update-btn").textContent).toBe("Restart to update");
  el("update-btn").dispatchEvent(new MouseEvent("click", { detail: 2 }));
  await vi.advanceTimersByTimeAsync(1000);
  el("update-btn").dispatchEvent(new MouseEvent("click", { detail: 3 })); // still clicking a second later
  await flush();
  expect(count("install_update_cmd")).toBe(0);
  const held = new KeyboardEvent("keydown", { key: "Enter", repeat: true, cancelable: true });
  el("update-btn").dispatchEvent(held);
  expect(held.defaultPrevented).toBe(true);
});

test("switching to Manual during a check keeps Checking… until it ends", async () => {
  let answer = (_: string | null) => {};
  const check_update_cmd = new Promise<string | null>((r) => (answer = r));
  await openSettings(await start({ check_update_cmd }));
  await click("update-btn");
  const select = el<HTMLSelectElement>("auto-update");
  select.value = "manual";
  select.dispatchEvent(new Event("change"));
  await flush();
  expect(el("update-btn").textContent).toBe("Checking…");
  answer(null);
  await flush();
  expect(el("update-btn").textContent).toBe("Check for updates");
});

test("Check for updates: a failure says so", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  await openSettings(
    await start({ check_update_cmd: new Error("offline") }, { advanced: { autoUpdate: false } }),
  );
  await click("update-btn");
  expect(toast()).toBe("Could not check for updates");
  expect(el("update-btn").textContent).toBe("Check for updates");
});

test("a failed install says so and can be tried again", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  await openSettings(
    await start({ check_update_cmd: "0.6.0", install_update_cmd: new Error("blocked") }),
  );
  expect(el("update-btn").textContent).toBe("Restart to update");
  await click("update-btn");
  expect(toast()).toBe("Could not update");
  expect(el("update-btn").textContent).toBe("Restart to update");
});

test("a failed install from the tray says so too", async () => {
  await start();
  const [event, handler] = listen.mock.calls[0];
  expect(event).toBe("update-failed");
  handler();
  expect(toast()).toBe("Could not update");
});

test("the ready message does not replace a failed install from the tray", async () => {
  isVisible.mockResolvedValue(false);
  await start({ check_update_cmd: "0.6.0" });
  isVisible.mockResolvedValue(true); // the failure opens the window, which gives it the focus
  listen.mock.calls[0][1]();
  await focus();
  expect(toast()).toBe("Could not update");
});

test("Vietnamese", async () => {
  await start({ check_update_cmd: "0.6.0" }, { advanced: { language: "vi" } });
  expect(toast()).toBe("Focux 0.6.0 đã sẵn sàng. Khởi động lại để cập nhật.");
  expect(invoke).toHaveBeenCalledWith("set_tray_labels_cmd", {
    open: "Mở Focux",
    exit: "Thoát",
    update: "Khởi động lại để cập nhật",
  });
});
