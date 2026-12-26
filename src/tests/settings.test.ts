// @vitest-environment jsdom
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { invoke, mockBackend } from "./setup";
import { RELEASE_NOTES } from "../releaseNotes";
import { DEFAULT_CONFIG, loadConfig, saveConfig } from "../services/config";

const backend: Record<string, unknown> = {
  fetch_apps: [],
  load_config_json_cmd: '{"advanced":{"language":"vi"}}',
  get_launch_with_windows_cmd: false,
  set_launch_with_windows_cmd: false,
  export_config_cmd: true,
};

document.body.innerHTML = '<div id="app-container"></div>';
mockBackend(backend);
const { navigateTo } = await import("../main");
await vi.waitFor(() =>
  expect(invoke.mock.calls.some(([cmd]) => cmd === "set_launch_with_windows_cmd")).toBe(true),
);

const el = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
// Mock call history is cleared before each test.
const startupLabels = invoke.mock.calls
  .filter(([cmd]) => cmd === "set_tray_labels_cmd")
  .map(([, args]) => args);
const flush = () => vi.advanceTimersByTimeAsync(50);
const toast = () => el("app-toast")?.textContent;
const argsOf = (cmd: string) =>
  invoke.mock.calls.filter(([c]) => c === cmd).map(([, args]) => args);
const savedFile = () => JSON.parse(argsOf("save_config_json_cmd").at(-1).configJson);

async function change(id: string, value: string | boolean) {
  const control = el<HTMLInputElement>(id);
  if (typeof value === "boolean") control.checked = value;
  else control.value = value;
  control.dispatchEvent(new Event("change"));
  await flush();
}

async function click(id: string) {
  el(id).click();
  await flush();
}

async function importText(text: string) {
  Object.defineProperty(el("import-config-file"), "files", {
    value: [{ text: async () => text }],
  });
  el("import-config-file").dispatchEvent(new Event("change"));
  await flush();
}

beforeEach(async () => {
  vi.useFakeTimers();
  mockBackend(backend);
  await saveConfig(DEFAULT_CONFIG);
  navigateTo("settings");
  await flush();
  el("app-toast")?.remove();
  invoke.mockClear();
});

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

test("a scan limit applies on change and shows the value after limits", async () => {
  await change("index-limit", "999999");
  expect(argsOf("set_folder_index_options_cmd").at(-1)).toEqual({
    maxDepth: 6,
    maxEntries: 200000,
  });
  expect(savedFile().advanced.indexLimit).toBe(200000);
  expect(el<HTMLInputElement>("index-limit").value).toBe("200000");
  expect(toast()).toBeUndefined();
});

test("an emptied number field goes back to the value in use", async () => {
  await change("index-depth", "");
  expect(savedFile().advanced.indexDepth).toBe(6);
  expect(el<HTMLInputElement>("index-depth").value).toBe("6");
});

test("the settings shortcut applies on change, also in the key guide", async () => {
  await change("open-settings-shortcut", "Alt+S");
  expect(loadConfig().shortcut.openSettingsShortcut).toBe("Alt+S");
  expect(el("settings-tab-shortcut").textContent).toContain("Alt+S");
  expect(el("settings-tab-shortcut").textContent).not.toContain("Ctrl+S");
});

test("launch with Windows applies on change", async () => {
  mockBackend({ ...backend, set_launch_with_windows_cmd: true });
  await change("launch-with-windows", true);
  expect(argsOf("set_launch_with_windows_cmd")).toEqual([{ enabled: true }]);
  expect(savedFile().advanced.launchWithWindows).toBe(true);
  expect(el<HTMLInputElement>("launch-with-windows").checked).toBe(true);
});

test("launch with Windows shows what Windows accepted", async () => {
  await change("launch-with-windows", true);
  expect(el<HTMLInputElement>("launch-with-windows").checked).toBe(false);
  expect(savedFile().advanced.launchWithWindows).toBe(false);
});

test("a failed save says so", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  mockBackend({ ...backend, save_config_json_cmd: new Error("disk full") });
  await change("index-depth", "9");
  expect(toast()).toBe("Could not save");
});

test("Esc leaves the field first, so a number still being typed is applied", async () => {
  const field = el<HTMLInputElement>("index-depth");
  // Browsers fire change when an edited field loses focus; jsdom does not.
  field.addEventListener("blur", () => field.dispatchEvent(new Event("change")));
  field.focus();
  field.value = "9";
  field.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
  await flush();
  expect(el("search-bar")).not.toBeNull();
  expect(savedFile().advanced.indexDepth).toBe(9);
});

test("the language select keeps the focus after a change", async () => {
  await change("language-select", "vi");
  expect(document.activeElement).toBe(el("language-select"));
  expect(el("settings-back-btn").textContent).toBe("Quay lại tìm kiếm");
});

test("the tray menu follows the language, also after import and reset", async () => {
  const vi = { open: "Mở Focux", update: "Khởi động lại để cập nhật", exit: "Thoát" };
  const en = { open: "Open Focux", update: "Restart to update", exit: "Exit" };
  await change("language-select", "vi");
  expect(argsOf("set_tray_labels_cmd").at(-1)).toEqual(vi);
  await click("settings-reset-btn");
  await click("settings-reset-btn");
  expect(argsOf("set_tray_labels_cmd").at(-1)).toEqual(en);
  await importText(JSON.stringify({ advanced: { language: "vi" } }));
  expect(argsOf("set_tray_labels_cmd").at(-1)).toEqual(vi);
});

test("startup sends the tray labels in the saved language", () => {
  expect(startupLabels).toEqual([{ open: "Mở Focux", update: "Khởi động lại để cập nhật", exit: "Thoát" }]);
});

test("the release notes tab follows the language", async () => {
  const heading = () => el("settings-tab-notes").querySelector("h3")?.textContent;
  const firstHeading = (notes: string) => notes.match(/^## (.*)$/m)?.[1].trim();
  expect(heading()).toBe(firstHeading(RELEASE_NOTES.en));
  await change("language-select", "vi");
  expect(heading()).toBe(firstHeading(RELEASE_NOTES.vi));
  expect(heading()).not.toBe(firstHeading(RELEASE_NOTES.en));
});

test("launch with Windows stays on when Windows refuses to turn it off", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  mockBackend({
    ...backend,
    get_launch_with_windows_cmd: true,
    set_launch_with_windows_cmd: new Error("access denied"),
  });
  await change("launch-with-windows", false);
  expect(el<HTMLInputElement>("launch-with-windows").checked).toBe(true);
});

test("a number typed while another setting is still being applied is kept", async () => {
  el<HTMLInputElement>("index-depth").value = "9";
  el("index-depth").dispatchEvent(new Event("change"));
  el<HTMLInputElement>("index-limit").value = "30000";
  await flush();
  expect(el<HTMLInputElement>("index-limit").value).toBe("30000");
});

test("a second click while the save dialog is open does not ask again", async () => {
  let close = (_: boolean) => {};
  mockBackend({ ...backend, export_config_cmd: new Promise<boolean>((r) => (close = r)) });
  await click("export-config-btn");
  await click("export-config-btn");
  expect(argsOf("export_config_cmd")).toHaveLength(1);
  close(false);
  await flush();
  await click("export-config-btn");
  expect(argsOf("export_config_cmd")).toHaveLength(2);
});

test("an imported config that cannot be saved is still applied, and says so", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  mockBackend({ ...backend, save_config_json_cmd: new Error("disk full") });
  await importText(JSON.stringify({ advanced: { indexDepth: 3 } }));
  expect(toast()).toBe("Could not save");
  expect(el<HTMLInputElement>("index-depth").value).toBe("3");
  expect(argsOf("set_folder_index_options_cmd").at(-1)).toEqual({ maxDepth: 3, maxEntries: 25000 });
});

test.each(["[]", "null", "5", '{"shortcut":"Ctrl+K"}', '{"advanced":{"depth":3}}', '{"name":"focux","version":"1.0.0"}'])(
  "JSON that is not a Focux config is refused: %s",
  async (text) => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    await importText(text);
    expect(toast()).toBe("Could not import");
    expect(argsOf("save_config_json_cmd")).toEqual([]);
  },
);

test("reset stays on the tab it was pressed from", async () => {
  document.querySelector<HTMLElement>('[data-tab="shortcut"]')!.click();
  await click("settings-reset-btn");
  await click("settings-reset-btn");
  expect(document.querySelector<HTMLElement>(".settings-tab.active")?.dataset.tab).toBe("shortcut");
  expect(el("settings-tab-shortcut").classList.contains("active")).toBe(true);
});

test("leaving Settings while a change is applied does not bring it back", async () => {
  el<HTMLSelectElement>("language-select").value = "vi";
  el("language-select").dispatchEvent(new Event("change"));
  navigateTo("search");
  await flush();
  expect(el("search-bar")).not.toBeNull();
});

test("reset needs a second press and restores every setting", async () => {
  await change("index-depth", "9");
  await change("language-select", "vi");
  await click("settings-reset-btn");
  expect(el("settings-reset-btn").textContent).toBe("Nhấn lần nữa để đặt lại");
  expect(loadConfig().advanced.indexDepth).toBe(9);
  await click("settings-reset-btn");
  expect(savedFile()).toEqual(DEFAULT_CONFIG);
  expect(argsOf("set_folder_index_options_cmd").at(-1)).toEqual({ maxDepth: 6, maxEntries: 25000 });
  expect(el<HTMLInputElement>("index-depth").value).toBe("6");
  expect(toast()).toBe("Settings reset");
});

test("the reset confirmation expires after 3 seconds", async () => {
  await change("index-depth", "9");
  await click("settings-reset-btn");
  await vi.advanceTimersByTimeAsync(3000);
  expect(el("settings-reset-btn").textContent).toBe("Reset config to default");
  await click("settings-reset-btn");
  expect(loadConfig().advanced.indexDepth).toBe(9);
});

test("a double-click does not confirm a reset", async () => {
  await change("index-depth", "9");
  for (const detail of [1, 2]) {
    el("settings-reset-btn").dispatchEvent(new MouseEvent("click", { detail }));
  }
  await flush();
  expect(loadConfig().advanced.indexDepth).toBe(9);
  expect(el("settings-reset-btn").textContent).toBe("Press again to reset");
});

test("a held Enter does not confirm a reset", () => {
  const held = (repeat: boolean) => {
    const e = new KeyboardEvent("keydown", { key: "Enter", repeat, cancelable: true });
    el("settings-reset-btn").dispatchEvent(e);
    return e.defaultPrevented;
  };
  expect(held(false)).toBe(false);
  expect(held(true)).toBe(true);
});

test("export sends the config to the save dialog and says when it is written", async () => {
  await click("export-config-btn");
  expect(JSON.parse(argsOf("export_config_cmd")[0].configJson)).toEqual(DEFAULT_CONFIG);
  expect(toast()).toBe("Config exported");
});

test("a cancelled export says nothing", async () => {
  mockBackend({ ...backend, export_config_cmd: false });
  await click("export-config-btn");
  expect(toast()).toBeUndefined();
});

test("a failed export says so", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  mockBackend({ ...backend, export_config_cmd: new Error("access denied") });
  await click("export-config-btn");
  expect(toast()).toBe("Could not export");
});

test("Import is a button that opens the file picker", async () => {
  const opened = vi.spyOn(el<HTMLInputElement>("import-config-file"), "click");
  await click("import-config-btn");
  expect(el("import-config-btn").tagName).toBe("BUTTON");
  expect(opened).toHaveBeenCalledOnce();
});

test("an imported config applies at once", async () => {
  await importText(JSON.stringify({ advanced: { indexDepth: 3, launchWithWindows: true } }));
  expect(argsOf("set_folder_index_options_cmd").at(-1)).toEqual({ maxDepth: 3, maxEntries: 25000 });
  expect(argsOf("set_launch_with_windows_cmd").at(-1)).toEqual({ enabled: true });
  expect(el<HTMLInputElement>("index-depth").value).toBe("3");
});

test("a file that is not a config says so and changes nothing", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  await importText("not json");
  expect(toast()).toBe("Could not import");
  expect(argsOf("save_config_json_cmd")).toEqual([]);
});
