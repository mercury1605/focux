// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { clip, hide, isFocused, invoke, mockBackend, onFocusChanged, setSize } from "./setup";
import { USAGE_KEY } from "../services/usage";
import { renderTips } from "../utils/html";
import { PIXEL_ART } from "../utils/pixelArt";

const apps = ["Alpha", "Beta", "Gamma"].map((name) => ({
  name,
  path: `C:\\${name}.exe`,
  kind: "App",
  icon: "data:,",
}));
const backend = {
  fetch_apps: apps,
  search_clipboard_cmd: [clip("clip-1", "first"), clip("clip-2", "second")],
  delete_clipboard_item_cmd: true,
  copy_clipboard_item_cmd: true,
};

document.body.innerHTML = '<div id="app-container"></div>';
mockBackend(backend);
const { navigateTo } = await import("../main");
// Startup ends by applying launch-with-windows; wait for it so the startup test sees all of it.
await vi.waitFor(() =>
  expect(invoke).toHaveBeenCalledWith("set_launch_with_windows_cmd", {
    enabled: false,
  }),
);
// Mock call history is cleared before each test, so record startup resizes now.
const startupResizes = setSize.mock.calls.length;
const focusChanged = onFocusChanged.mock.calls[0][0];
const collapsed = () =>
  document.getElementById("app")?.classList.contains("collapsed");

const input = () => document.getElementById("search-bar") as HTMLInputElement;
const titles = () =>
  [...document.querySelectorAll(".result-title")].map((e) => e.textContent);
const active = () =>
  document.querySelector(".result-item.active .result-title")?.textContent;
const flush = () => vi.advanceTimersByTimeAsync(100);
const argsOf = (cmd: string) =>
  invoke.mock.calls.filter(([c]) => c === cmd).map(([, args]) => args);

async function press(
  key: string,
  init: KeyboardEventInit = {},
  target: EventTarget = input(),
) {
  const event = new KeyboardEvent("keydown", {
    key,
    bubbles: true,
    cancelable: true,
    ...init,
  });
  target.dispatchEvent(event);
  await flush();
  return event;
}

async function type(value: string) {
  input().value = value;
  input().dispatchEvent(new Event("input"));
  await flush();
}

beforeEach(async () => {
  vi.useFakeTimers();
  localStorage.removeItem(USAGE_KEY);
  mockBackend(backend);
  document.getElementById("app-toast")?.remove();
  navigateTo("search");
  await flush();
});

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

test("leaving Settings puts focus back in the search bar", async () => {
  await press("s", { ctrlKey: true });
  await press("Escape", {}, document);
  expect(document.activeElement).toBe(input());
});

test("Settings opens on Advanced and has no appearance controls", async () => {
  await press("s", { ctrlKey: true });
  const activeTab = document.querySelector<HTMLElement>(".settings-tab.active");
  expect(activeTab?.dataset.tab).toBe("advanced");
  expect(document.querySelectorAll(".settings-tab")).toHaveLength(3);
  expect(
    document.querySelector('input[type="range"], #theme-select, #bg-image-file, #app-font-file'),
  ).toBeNull();
  await press("Escape", {}, document);
});

async function chooseLanguage(value: string) {
  const select = document.getElementById("language-select") as HTMLSelectElement;
  select.value = value;
  select.dispatchEvent(new Event("change"));
  await flush();
}

test("changing the language stays on the Advanced tab", async () => {
  await press("s", { ctrlKey: true });
  await chooseLanguage("vi");
  expect(document.querySelector<HTMLElement>(".settings-tab.active")?.dataset.tab).toBe("advanced");
  expect(document.getElementById("settings-back-btn")).not.toBeNull();
  await chooseLanguage("en");
  await press("Escape", {}, document);
});

test("kinds and sizes are in Vietnamese when the language is", async () => {
  mockBackend({
    ...backend,
    search_files_cmd: { items: [{ name: "a.txt", path: "C:\\vi\\a.txt", kind: "File", sizeBytes: 5 }], scanning: false },
    search_folders_cmd: { items: [{ name: "b", path: "C:\\vi\\b", kind: "Folder" }], scanning: false },
    get_file_preview_cmd: { kind: "too-large" },
    search_clipboard_cmd: [
      { ...clip("clip-1", ""), name: "Clipboard Image", clipboardType: "image", clipboardImageDataUrl: "data:," },
      { ...clip("clip-2", "\nsecond line"), name: "Clipboard Text" },
      clip("clip-3", "third"),
    ],
  });
  await press("s", { ctrlKey: true });
  await chooseLanguage("vi");
  await press("Escape", {}, document);

  const rowKind = () => document.querySelector(".result-kind")?.textContent;
  const callKind = () => document.querySelector(".preview-meta span")?.textContent;
  for (const [query, kind] of [
    ["alpha", "Ứng dụng"],
    ["@d b", "Thư mục"],
    ["@f a", "Tệp"],
    [">restart", "Hệ thống"],
    ["=1+1", "Phép tính"],
  ]) {
    await type(query);
    expect([query, rowKind(), callKind()]).toEqual([query, kind, kind]);
  }
  await type("@c");
  expect(rowKind()).toBe("Clipboard");
  expect(titles()).toEqual(["Ảnh clipboard", "Văn bản clipboard", "third"]);
  expect(document.querySelector(".preview-image")?.getAttribute("alt")).toBe("Ảnh clipboard");
  await type("@f a");
  expect(document.querySelector(".preview-meta")?.textContent).toContain("5 byte");
  expect(document.querySelector(".preview-meta")?.textContent).not.toContain("bytes");
  expect(document.querySelector(".preview-box")?.textContent).toBe("Ảnh quá lớn để xem trước");

  await press("s", { ctrlKey: true });
  await chooseLanguage("en");
  await press("Escape", {}, document);
});

test("startup leaves the window size alone", () => {
  expect(startupResizes).toBe(0);
});

test("Enter in @c copies the original entry by id and hides", async () => {
  await type("@c");
  await press("ArrowDown");
  await press("Enter");
  expect(argsOf("copy_clipboard_item_cmd")).toEqual([{ entryId: "clip-2" }]);
  expect(hide).toHaveBeenCalled();
  expect(input().value).toBe("");
  expect(argsOf("launch_app")).toEqual([]);
});

test("Ctrl+C in @c copies the original entry by id", async () => {
  await type("@c");
  await press("c", { ctrlKey: true });
  expect(argsOf("copy_clipboard_item_cmd")).toEqual([{ entryId: "clip-1" }]);
  expect(hide).toHaveBeenCalled();
});

test("a failed copy shows an error and stays open", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  mockBackend({ ...backend, copy_clipboard_item_cmd: new Error("busy") });
  await type("@c");
  await press("Enter");
  expect(argsOf("copy_clipboard_item_cmd")).toHaveLength(1);
  expect(hide).not.toHaveBeenCalled();
  expect(input().value).toBe("@c");
  expect(document.getElementById("app-toast")?.textContent).toBe("Could not copy");
  expect(document.getElementById("app-toast")?.classList.contains("error")).toBe(true);
});

test("double-click on a clipboard row copies and hides", async () => {
  await type("@c");
  document.querySelector(".result-item")!.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
  await flush();
  expect(hide).toHaveBeenCalled();
});

test("Esc with zero results hides the launcher and collapses the panel", async () => {
  await type("zzzzzz");
  expect(titles()).toEqual([]);
  await press("Escape");
  expect(hide).toHaveBeenCalledOnce();
  expect(collapsed()).toBe(true);
});

test("clipboard titles use the reading font, app titles do not", async () => {
  await type("@c");
  expect(document.querySelector(".result-title")?.classList.contains("reading")).toBe(true);
  await type("a");
  expect(document.querySelectorAll(".result-title").length).toBeGreaterThan(0);
  expect(document.querySelector(".result-title.reading")).toBeNull();
});

const since = () => document.querySelector<HTMLElement>(".caller")?.style.getPropertyValue("--since");

test("the preview shows the selected item as a call", async () => {
  await type("a");
  const caller = document.querySelector(".caller")!;
  expect(caller.classList.contains("small")).toBe(false);
  expect(caller.querySelectorAll(".cloud")).toHaveLength(2);
  expect(caller.querySelectorAll(".ring")).toHaveLength(4);
  expect([...caller.querySelectorAll("img")].every((img) => img.getAttribute("alt") === "")).toBe(true);
  expect(document.querySelector(".preview-title")?.textContent).toBe("Alpha");
  await type("@c");
  expect(document.querySelector(".caller")).toBeNull();
});

test("a file gets the small caller screen, then its content, then its path", async () => {
  mockBackend({
    ...backend,
    search_files_cmd: { items: [{ name: "a.txt", path: "C:\\call\\a.txt", kind: "File", sizeBytes: 5 }], scanning: false },
    get_file_preview_cmd: { kind: "text", text: "hello", truncated: false },
  });
  await type("@f");
  expect(document.querySelector(".caller.small")).not.toBeNull();
  expect(document.querySelector(".cloud")).toBeNull();
  const box = document.querySelector(".preview-box")!;
  expect(box.textContent).toBe("hello");
  const path = document.querySelector(".preview-path")!;
  expect(box.compareDocumentPosition(path) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});

test("ringing restarts on a new selection and a late icon only swaps the pictures", async () => {
  let loadIcon = (_: string) => {};
  mockBackend({
    ...backend,
    fetch_apps: ["Ring one", "Ring two"].map((name) => ({ name, path: `C:\\${name}.exe`, kind: "App" })),
    get_app_icon_cmd: new Promise<string>((resolve) => (loadIcon = resolve)),
  });
  navigateTo("search");
  await flush();
  await type("ring");
  expect(since()).toBe("0ms");
  const [caller, row] = [document.querySelector(".caller"), document.querySelector(".result-item")];
  loadIcon("data:,ring");
  await flush();
  const icon = document.querySelector(".preview-icon");
  expect(icon?.getAttribute("src")).toBe("data:,ring");
  expect(icon?.classList.contains("art")).toBe(false);
  // The same elements: a redraw would lose the scroll position and a click in progress.
  expect(document.querySelector(".caller")).toBe(caller);
  expect(document.querySelector(".result-item")).toBe(row);
  await vi.advanceTimersByTimeAsync(200);
  await press("ArrowDown");
  expect(since()).toBe("0ms");
});

test("ringing carries on when a file preview loads, and the list is left alone", async () => {
  let loadPreview = (_: unknown) => {};
  mockBackend({
    ...backend,
    search_files_cmd: { items: [{ name: "late.txt", path: "C:\\call\\late.txt", kind: "File", sizeBytes: 5 }], scanning: false },
    get_file_preview_cmd: new Promise((resolve) => (loadPreview = resolve)),
  });
  await type("@f");
  expect(since()).toBe("0ms");
  const row = document.querySelector(".result-item");
  await vi.advanceTimersByTimeAsync(200);
  loadPreview({ kind: "text", text: "hello", truncated: false });
  await flush();
  expect(document.querySelector(".preview-box")?.textContent).toBe("hello");
  expect(parseFloat(since()!)).toBeLessThanOrEqual(-200);
  expect(document.querySelector(".result-item")).toBe(row);
});

test("a file preview that fails is asked for once and says so", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  mockBackend({
    ...backend,
    search_files_cmd: { items: [{ name: "gone.txt", path: "C:\\call\\gone.txt", kind: "File", sizeBytes: 5 }], scanning: false },
    get_file_preview_cmd: new Error("gone"),
  });
  await type("@f");
  expect(argsOf("get_file_preview_cmd")).toHaveLength(1);
  expect(document.querySelector(".preview-box")?.textContent).toBe("Preview not available");
});

describe("file previews in a new search", () => {
  const previewText = () => document.querySelector(".preview-box")?.textContent;
  const serve = (preview: unknown, ...names: string[]) =>
    mockBackend({
      ...backend,
      search_files_cmd: {
        items: names.map((name) => ({ name, path: `C:\\again\\${name}`, kind: "File", sizeBytes: 5 })),
        scanning: false,
      },
      get_file_preview_cmd: preview,
    });
  const text = (value: string) => ({ kind: "text", text: value, truncated: false });

  test.each<[string, () => unknown]>([
    ["Escape", () => press("Escape")],
    ["losing the focus", () => focusChanged({ payload: false })],
    ["emptying the box", () => type("")],
    [
      "Settings",
      async () => {
        await press("s", { ctrlKey: true });
        await press("Escape", {}, document);
      },
    ],
  ])("show the current content after %s", async (_, leave) => {
    serve(text("old"), "a.txt");
    await type("@f a");
    expect(previewText()).toBe("old");
    await leave();
    await flush();
    serve(text("new"), "a.txt");
    await type("@f a");
    expect(previewText()).toBe("new");
  });

  test("are asked for again after a failure, but not within one search", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    serve(new Error("locked"), "b.txt", "c.txt");
    await type("@f a");
    await press("ArrowDown");
    await press("ArrowUp");
    await type("@f ab");
    expect(argsOf("get_file_preview_cmd")).toHaveLength(2);
    expect(previewText()).toBe("Preview not available");

    await press("Escape");
    serve(text("free"), "b.txt", "c.txt");
    await type("@f a");
    expect(previewText()).toBe("free");
  });
});

test("every visible app gets its icon, not only the first ten", async () => {
  mockBackend({
    ...backend,
    fetch_apps: Array.from({ length: 25 }, (_, i) => ({ name: `Many ${i}`, path: `C:\\many${i}.exe`, kind: "App" })),
    get_app_icon_cmd: "data:,many",
  });
  navigateTo("search");
  await flush();
  await type("m");
  const icons = [...document.querySelectorAll(".result-icon")].map((img) => img.getAttribute("src"));
  expect(icons.length).toBeGreaterThan(10);
  expect(new Set(icons)).toEqual(new Set(["data:,many"]));
});

test("the Delete button gives focus back to the search bar", async () => {
  await type("@c");
  const button = document.getElementById("clipboard-delete-btn")!;
  button.focus();
  button.click();
  await flush();
  expect(document.activeElement).toBe(input());
});

test("searching again for the same item rings again", async () => {
  await type("a");
  await vi.advanceTimersByTimeAsync(1000);
  await press("Escape");
  await type("a");
  expect(since()).toBe("0ms");
});

test("a clipboard entry is a text message", async () => {
  mockBackend({ ...backend, search_clipboard_cmd: [{ ...clip("m1", "<b>hi</b>"), charCount: 9 }] });
  await type("@c");
  const bubble = document.querySelector(".bubble")!;
  expect(bubble.textContent).toBe("<b>hi</b>");
  expect(bubble.querySelector("b")).toBeNull();
  expect(document.querySelector(".preview-title")).toBeNull();
  const info = document.querySelector(".preview-info")!;
  expect(info.textContent).toContain("9 chars");
  expect(info.querySelector("#clipboard-delete-btn")).not.toBeNull();
});

test("an image entry shows the picture and no character count", async () => {
  const image = {
    ...clip("m2", ""),
    name: "Image",
    clipboardType: "image",
    clipboardImageDataUrl: "data:,pic",
    charCount: 0,
  };
  mockBackend({ ...backend, search_clipboard_cmd: [image] });
  await type("@c");
  const picture = document.querySelector(".bubble img");
  expect(picture?.getAttribute("src")).toBe("data:,pic");
  expect(picture?.getAttribute("alt")).toBe("Clipboard Image");
  expect(document.querySelector(".preview-info")?.textContent).not.toContain("chars");
});

test("each kind without its own icon gets its pixel icon", async () => {
  const icon = () => document.querySelector(".result-icon")?.getAttribute("src");
  await type("@c");
  expect(icon()).toBe(PIXEL_ART.clipboard);
  await type(">");
  expect(icon()).toBe(PIXEL_ART.system);
  await type("= 1 + 1");
  expect(icon()).toBe(PIXEL_ART.calc);
});

test("an icon that loads late shows without another key press, also after Settings", async () => {
  const icon = () => document.querySelector(".result-icon")?.getAttribute("src");
  let loadIcon = (_: string) => {};
  const lateApp = () => ({
    ...backend,
    fetch_apps: [{ name: "Late", path: "C:\\late.exe", kind: "App" }],
    get_app_icon_cmd: new Promise<string>((resolve) => (loadIcon = resolve)),
  });
  mockBackend(lateApp());
  navigateTo("search");
  await flush();
  await type("late");
  expect(icon()).toBe(PIXEL_ART.app);
  loadIcon("data:,late");
  await flush();
  expect(icon()).toBe("data:,late");

  // Settings and back fetches the apps again, without icons.
  mockBackend(lateApp());
  navigateTo("settings");
  navigateTo("search");
  await flush();
  await type("late");
  // Nothing found by now: the icon must not redraw the empty state without its phone.
  await type("zzzz");
  loadIcon("data:,again");
  await flush();
  expect(document.querySelector(".mascot")).not.toBeNull();
  await type("late");
  expect(icon()).toBe("data:,again");
});

test("the mode tag shows the icon of the mode", async () => {
  const icon = () => document.getElementById("mode-icon");
  await type("a");
  expect(icon()?.getAttribute("src")).toBe(PIXEL_ART.app);
  expect(icon()?.getAttribute("alt")).toBe("");
  await type(">");
  expect(icon()?.getAttribute("src")).toBe(PIXEL_ART.system);
});

test("nothing found shows the phone, and results bring the panes back", async () => {
  const app = () => document.getElementById("app");
  await type("zzzz");
  expect(document.querySelector(".mascot")?.getAttribute("alt")).toBe("");
  expect(app()?.classList.contains("no-results")).toBe(true);
  expect(document.getElementById("results-list")?.textContent?.trim()).toBe("No results found");
  await type("a");
  expect(document.querySelector(".mascot")).toBeNull();
  expect(app()?.classList.contains("no-results")).toBe(false);
});

const listText = () => document.getElementById("results-list")?.textContent?.trim();
const report = { name: "report.txt", path: "C:\\scan\\report.txt", kind: "File", sizeBytes: 5 };

test.each([
  ["@f report", "search_files_cmd"],
  ["@d report", "search_folders_cmd"],
])("%s says it is scanning, then shows what the scan found", async (query, cmd) => {
  mockBackend({ ...backend, [cmd]: { items: [], scanning: true } });
  await type(query);
  expect(listText()).toBe("Still scanning…");
  expect(document.querySelector(".mascot")).toBeNull();

  mockBackend({ ...backend, [cmd]: { items: [report], scanning: true } });
  await vi.advanceTimersByTimeAsync(600);
  expect(titles()).toEqual(["report.txt"]);

  // A list with matches is left alone, even though the scan goes on.
  await vi.advanceTimersByTimeAsync(2000);
  expect(argsOf(cmd)).toHaveLength(1);
});

test("the phone only appears once the scan has ended", async () => {
  mockBackend({ ...backend, search_files_cmd: { items: [], scanning: true } });
  await type("@f report");
  await vi.advanceTimersByTimeAsync(1100);
  expect(argsOf("search_files_cmd").length).toBeGreaterThan(1);
  expect(document.querySelector(".mascot")).toBeNull();

  mockBackend({ ...backend, search_files_cmd: { items: [], scanning: false } });
  await vi.advanceTimersByTimeAsync(2000);
  expect(listText()).toBe("No results found");
  expect(document.querySelector(".mascot")).not.toBeNull();
  expect(argsOf("search_files_cmd")).toHaveLength(1);
});

test.each([
  ["typing something else", () => type("a")],
  ["Esc", () => press("Escape")],
  ["opening Settings", async () => navigateTo("settings")],
])("%s stops the repeated search", async (_, leave) => {
  mockBackend({ ...backend, search_files_cmd: { items: [], scanning: true } });
  await type("@f report");
  await leave();
  const before = argsOf("search_files_cmd").length;
  await vi.advanceTimersByTimeAsync(2000);
  expect(argsOf("search_files_cmd")).toHaveLength(before);
});

test("text typed during the startup search is searched too", async () => {
  let loadApps = (_: unknown) => {};
  let answer = (_: unknown) => {};
  mockBackend({
    ...backend,
    fetch_apps: new Promise((resolve) => (loadApps = resolve)),
    search_files_cmd: new Promise((resolve) => (answer = resolve)),
  });
  navigateTo("search");
  await type("@f rep");
  loadApps(apps);
  await flush();
  await type("@f report");
  answer({ items: [], scanning: true });
  await flush();
  expect(argsOf("search_files_cmd")).toEqual([{ query: "rep" }, { query: "report" }]);
});

test("a prefix still being typed shows no phone", async () => {
  await type("@");
  expect(document.querySelector(".mascot")).toBeNull();
  expect(document.getElementById("app")?.classList.contains("no-results")).toBe(false);
});

test("an unfinished sum shows no phone", async () => {
  await type("= 1 +");
  expect(document.getElementById("results-list")?.textContent?.trim()).toBe("No results found");
  expect(document.querySelector(".mascot")).toBeNull();
  expect(document.getElementById("app")?.classList.contains("no-results")).toBe(false);
});

test("Esc resets the mode badge, tips and placeholder to app search", async () => {
  const { t } = await import("../services/i18n");
  await type("@c");
  expect(document.getElementById("mode-badge")?.textContent).toBe(
    t("search.mode.clipboard", "en"),
  );
  await press("Escape");
  expect(document.getElementById("mode-badge")?.textContent).toBe(
    t("search.mode.apps", "en"),
  );
  const tips = document.createElement("div");
  tips.innerHTML = renderTips(t("search.tips.apps", "en"));
  expect(document.getElementById("footer-tips")?.innerHTML).toBe(tips.innerHTML);
  expect(input().placeholder).toBe(t("search.placeholder.apps", "en"));
});

test("a search still running when Esc is pressed does not replace the list", async () => {
  let answer: (value: unknown) => void = () => {};
  mockBackend({
    ...backend,
    search_clipboard_cmd: new Promise((resolve) => (answer = resolve)),
  });
  await type("@c");
  await press("Escape");
  answer([clip("clip-9", "late")]);
  await flush();
  expect(titles()).not.toContain("late");
  expect(collapsed()).toBe(true);
});

test("a search not yet started when Esc is pressed does not replace the list", async () => {
  input().value = "Gam";
  input().dispatchEvent(new Event("input"));
  await press("Escape");
  expect(titles()).toEqual([]);
  expect(collapsed()).toBe(true);
});

test("Esc with results hides the launcher", async () => {
  await type("a");
  await press("Escape");
  expect(hide).toHaveBeenCalledOnce();
});

test("Esc in settings returns to the launcher", async () => {
  await press("s", { ctrlKey: true });
  expect(input()).toBeNull();
  await press("Escape", {}, document.body);
  expect(input()).not.toBeNull();
  expect(hide).not.toHaveBeenCalled();
});

test("arrows and Tab wrap around the list", async () => {
  await type("a");
  await press("ArrowUp");
  expect(active()).toBe("Gamma");
  await press("Tab");
  expect(active()).toBe("Alpha");
  await press("Tab", { shiftKey: true });
  expect(active()).toBe("Gamma");
});

test("Enter launches the selected app and hides the window", async () => {
  await type("a");
  await press("ArrowDown");
  await press("Enter");
  expect(argsOf("launch_app")).toEqual([{ path: "C:\\Beta.exe" }]);
  expect(hide).toHaveBeenCalledOnce();
});

test("= shows the result and Enter copies it and hides", async () => {
  const writeText = vi.fn(async () => {});
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  await type("=2+3*4");
  expect(titles()).toEqual(["14"]);
  expect(document.getElementById("mode-badge")?.textContent).toBe("CALC");
  await press("Enter");
  expect(writeText).toHaveBeenCalledWith("14");
  expect(argsOf("launch_app")).toEqual([]);
  expect(hide).toHaveBeenCalled();
  expect(input().value).toBe("");
});

test("a failed calculator copy shows an error and stays open", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  const writeText = vi.fn(async () => {
    throw new Error("denied");
  });
  Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
  await type("=2+3*4");
  await press("Enter");
  expect(hide).not.toHaveBeenCalled();
  expect(input().value).toBe("=2+3*4");
  expect(document.getElementById("app-toast")?.textContent).toBe("Could not copy");
});

test("an incomplete calculation shows no result", async () => {
  await type("=2+");
  expect(titles()).toEqual([]);
});

const toast = () => document.getElementById("app-toast")?.textContent;
const CONFIRM = "Press Enter again to confirm";
/** What the armed row and the preview say, or nothing when no command is armed. */
const armed = () =>
  [".result-item.active.armed .result-kind", ".preview-meta .armed"]
    .map((selector) => document.querySelector(selector)?.textContent)
    .filter(Boolean);

test("> lists the system commands and filters them", async () => {
  await type(">");
  expect(titles()).toEqual(["Lock", "Sleep", "Restart", "Shut down", "Sign out", "Empty Recycle Bin"]);
  expect(document.getElementById("mode-badge")?.textContent).toBe("SYSTEM");
  await type(">lo");
  expect(titles()).toEqual(["Lock"]);
  await type("> lo");
  expect(titles()).toEqual(["Lock"]);
  await type("@s");
  expect(document.getElementById("mode-badge")?.textContent).toBe("APP");
});

test("Lock runs on one Enter and hides the launcher", async () => {
  await type(">lock");
  await press("Enter");
  expect(argsOf("run_system_command_cmd")).toEqual([{ id: "lock" }]);
  expect(hide).toHaveBeenCalledOnce();
});

test("Restart runs only after a second Enter", async () => {
  await type(">restart");
  await press("Enter");
  expect(argsOf("run_system_command_cmd")).toEqual([]);
  expect(armed()).toEqual([CONFIRM, CONFIRM]);
  expect(toast()).toBeUndefined();
  expect(hide).not.toHaveBeenCalled();
  await press("Enter");
  expect(argsOf("run_system_command_cmd")).toEqual([{ id: "restart" }]);
  expect(hide).toHaveBeenCalledOnce();
});

test("a held Enter does not confirm", async () => {
  await type(">shut");
  await press("Enter");
  await press("Enter", { repeat: true });
  expect(argsOf("run_system_command_cmd")).toEqual([]);
});

test("moving the selection disarms the command", async () => {
  await type(">");
  await press("ArrowDown");
  await press("ArrowDown"); // Restart
  await press("Enter");
  expect(armed()).toHaveLength(2);
  await press("ArrowDown");
  expect(armed()).toEqual([]);
  await press("ArrowUp");
  expect(armed()).toEqual([]);
  await press("Enter");
  expect(argsOf("run_system_command_cmd")).toEqual([]);
});

test("typing, another key and a click on another row remove the armed mark", async () => {
  await type(">s");
  await press("ArrowDown"); // Restart
  await press("Enter");
  expect(armed()).toHaveLength(2);
  input().value = ">sh";
  input().dispatchEvent(new Event("input"));
  expect(armed()).toEqual([]); // at once, before the debounced search

  await type(">restart");
  await press("Enter");
  expect(armed()).toHaveLength(2);
  await press("Shift");
  expect(armed()).toEqual([]);

  await type(">");
  await press("ArrowDown");
  await press("ArrowDown"); // Restart
  await press("Enter");
  expect(armed()).toHaveLength(2);
  document.querySelector<HTMLElement>('.result-item[data-index="3"]')!.click();
  expect(active()).toBe("Shut down");
  document.querySelector<HTMLElement>('.result-item[data-index="2"]')!.click();
  expect(active()).toBe("Restart");
  expect(armed()).toEqual([]); // coming back does not count as the first Enter
  await press("Enter");
  expect(argsOf("run_system_command_cmd")).toEqual([]);
});

test("arming again starts a new 3 seconds", async () => {
  await type(">restart");
  await press("Enter");
  await vi.advanceTimersByTimeAsync(1900);
  await press("Shift");
  await press("Enter");
  await vi.advanceTimersByTimeAsync(2000); // the first 3 seconds are over
  expect(armed()).toHaveLength(2);
});

test("results that move the selection away remove the armed mark", async () => {
  await type(">");
  await press("ArrowDown");
  await press("ArrowDown"); // Restart
  typeFast(">s");
  typeFast(">"); // the list on screen is right again, but a search for it is on its way
  await press("Enter");
  expect(active()).toBe("Lock");
  expect(document.querySelector(".result-item.armed")).toBeNull();
  expect(document.querySelector(".results-list")?.textContent).not.toContain(CONFIRM);
  expect(argsOf("run_system_command_cmd")).toEqual([]);
});

/** Types without waiting for the results: the old list is still on screen. */
function typeFast(value: string) {
  input().value = value;
  input().dispatchEvent(new Event("input"));
}

test("Enter right after typing waits for the results of the new text", async () => {
  await type(">"); // Lock is selected
  typeFast(">restart");
  await press("Enter");
  expect(argsOf("run_system_command_cmd")).toEqual([]);
  expect(armed()).toEqual([CONFIRM, CONFIRM]);

  await type(">sleep");
  typeFast(">lock");
  await press("Enter");
  expect(argsOf("run_system_command_cmd")).toEqual([{ id: "lock" }]);

  typeFast("gamma"); // nothing was listed before
  await press("Enter");
  expect(argsOf("launch_app")).toEqual([{ path: "C:\\Gamma.exe" }]);
});

test("typing on, another key or Esc cancels an Enter that waits for results", async () => {
  await type(">");
  const enter = () => input().dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", cancelable: true }));
  typeFast(">loc");
  enter();
  typeFast(">lock");
  await flush();
  expect(titles()).toEqual(["Lock"]);
  typeFast(">sleep");
  enter();
  await press("Shift");
  expect(titles()).toEqual(["Sleep"]);
  typeFast(">lock");
  enter();
  await press("Escape");
  await type(">lock");
  expect(argsOf("run_system_command_cmd")).toEqual([]);
});

test.each([
  ["Esc", () => press("Escape")],
  ["clearing the box", async () => typeFast("")],
])("Enter works at once for the same text typed again after %s", async (_name, clear) => {
  await type(">lock");
  await clear();
  typeFast(">lock");
  await press("Enter");
  expect(argsOf("run_system_command_cmd")).toEqual([{ id: "lock" }]);
});

test("the old list cannot be moved in, clicked or opened while a search runs", async () => {
  const files = (names: string[]) => ({
    items: names.map((name) => ({ name, path: `C:\\slow\\${name}`, kind: "File" })),
    scanning: false,
  });
  mockBackend({ ...backend, search_files_cmd: files(["rep1", "rep2"]) });
  await type("@f rep");
  let finish = (_results: unknown) => {};
  mockBackend({ ...backend, search_files_cmd: new Promise((resolve) => (finish = resolve)) });
  await type("@f repo");

  const second = document.querySelector<HTMLElement>('.result-item[data-index="1"]')!;
  for (const key of ["ArrowDown", "ArrowUp", "Tab"]) {
    await press(key);
    expect([key, active()]).toEqual([key, "rep1"]);
  }
  second.click();
  second.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
  const tab = new KeyboardEvent("keydown", { key: "Tab", cancelable: true });
  input().dispatchEvent(tab);
  expect(tab.defaultPrevented).toBe(true); // or the focus would leave the search bar
  await press("Enter", { repeat: true }); // still held from before
  expect(active()).toBe("rep1");
  finish(files(["repo", "rep2"]));
  await flush();
  expect(active()).toBe("repo");
  expect(argsOf("launch_app")).toEqual([]);

  await press("ArrowDown");
  await press("Enter");
  expect(argsOf("launch_app")).toEqual([{ path: "C:\\slow\\rep2" }]);
});

test("files found by a later scan are not opened by an earlier Enter", async () => {
  mockBackend({ ...backend, search_files_cmd: { items: [], scanning: true } });
  typeFast("@f report");
  await press("Enter");
  mockBackend({ ...backend, search_files_cmd: { items: [report], scanning: false } });
  await vi.advanceTimersByTimeAsync(600);
  expect(titles()).toEqual(["report.txt"]);
  expect(argsOf("launch_app")).toEqual([]);
});

test.each([0, 1])("a click on row %i of the old list cancels a waiting Enter", async (index) => {
  await type(">");
  typeFast(">lock");
  input().dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", cancelable: true }));
  document.querySelector<HTMLElement>(`.result-item[data-index="${index}"]`)!.click();
  await flush();
  expect(titles()).toEqual(["Lock"]);
  expect(argsOf("run_system_command_cmd")).toEqual([]);
});

test("a waiting Enter opens nothing when nothing is found", async () => {
  await type(">");
  typeFast(">zzz");
  await press("Enter");
  await type(">lock");
  expect(argsOf("run_system_command_cmd")).toEqual([]);
});

test("Ctrl+D and Ctrl+C right after typing leave the old entry alone", async () => {
  await type("@c");
  typeFast("@c second");
  await press("d", { ctrlKey: true });
  typeFast("@c first");
  await press("c", { ctrlKey: true });
  expect(argsOf("delete_clipboard_item_cmd")).toEqual([]);
  expect(argsOf("copy_clipboard_item_cmd")).toEqual([]);
});

test("the confirmation expires after 3 seconds", async () => {
  await type(">sign");
  await press("Enter"); // takes 100 ms of the 3 seconds
  await vi.advanceTimersByTimeAsync(2899);
  expect(armed()).toHaveLength(2);
  await vi.advanceTimersByTimeAsync(1);
  expect(armed()).toEqual([]);
  await press("Enter");
  expect(argsOf("run_system_command_cmd")).toEqual([]);
  expect(armed()).toHaveLength(2);
});

test("a failed command shows a toast and keeps the launcher open", async () => {
  mockBackend({ ...backend, run_system_command_cmd: new Error("denied") });
  vi.spyOn(console, "error").mockImplementation(() => {});
  await type(">empty");
  await press("Enter");
  await press("Enter");
  expect(argsOf("run_system_command_cmd")).toEqual([{ id: "empty-recycle-bin" }]);
  expect(toast()).toBe("Command failed");
  expect(armed()).toEqual([]);
  expect(hide).not.toHaveBeenCalled();
});

test("a failed launch stays open, says so and records no usage", async () => {
  vi.spyOn(console, "error").mockImplementation(() => {});
  mockBackend({ ...backend, launch_app: new Error("path not found") });
  await type("a");
  await press("Enter");
  expect(hide).not.toHaveBeenCalled();
  expect(input().value).toBe("a");
  expect(toast()).toBe("Could not open");
  expect(localStorage.getItem(USAGE_KEY)).toBeNull();
  await press("Enter");
  expect(argsOf("launch_app")).toHaveLength(2);
});

test("a slow launch does not wipe what was typed meanwhile", async () => {
  let finish = () => {};
  mockBackend({ ...backend, launch_app: new Promise<void>((resolve) => (finish = resolve)) });
  await type("a");
  await press("Enter");
  await type("be");
  finish();
  await flush();
  expect(hide).not.toHaveBeenCalled();
  expect(input().value).toBe("be");
});

// The command stays unanswered until the returned function is called.
function pending(cmd: string) {
  let finish: (value: unknown) => void = () => {};
  mockBackend({ ...backend, [cmd]: new Promise((resolve) => (finish = resolve)) });
  return async () => {
    finish(true);
    await flush();
  };
}

describe.each([
  ["Empty Recycle Bin", "run_system_command_cmd", ">empty", 2],
  ["clipboard copy", "copy_clipboard_item_cmd", "@c", 1],
])("a slow %s", (_name, cmd, query, enters) => {
  let finish: () => Promise<void>;
  beforeEach(async () => {
    finish = pending(cmd);
    await type(query);
    for (let i = 0; i < enters; i++) await press("Enter");
    expect(argsOf(cmd)).toHaveLength(1);
  });

  test("does not wipe what was typed meanwhile", async () => {
    await type("be");
    await finish();
    expect(hide).not.toHaveBeenCalled();
    expect(input().value).toBe("be");
  });

  test("does not hide Settings", async () => {
    await press("s", { ctrlKey: true });
    await finish();
    expect(hide).not.toHaveBeenCalled();
    await press("Escape", {}, document.body);
  });

  test("clears the box and hides when nothing changed", async () => {
    expect(hide).not.toHaveBeenCalled();
    await finish();
    expect(hide).toHaveBeenCalledOnce();
    expect(input().value).toBe("");
  });
});

test("an item that is still opening is not opened again", async () => {
  const finish = pending("launch_app");
  await type("a");
  await press("Enter");
  await press("Enter");
  document.querySelector(".result-item")!.dispatchEvent(new MouseEvent("dblclick", { bubbles: true }));
  await finish();
  expect(argsOf("launch_app")).toEqual([{ path: "C:\\Alpha.exe" }]);
  expect(JSON.parse(localStorage.getItem(USAGE_KEY)!)["C:\\Alpha.exe"].count).toBe(1);

  // Once it has ended, the item opens again.
  await type("alpha");
  await press("Enter");
  expect(argsOf("launch_app")).toHaveLength(2);
  await finish();
});

test("another item opens while one is still opening", async () => {
  const finish = pending("launch_app");
  await type("a");
  await press("Enter");
  await press("ArrowDown");
  await press("Enter");
  expect(argsOf("launch_app")).toEqual([{ path: "C:\\Alpha.exe" }, { path: "C:\\Beta.exe" }]);
  await finish();
});

test("a system command that is still running is not started again", async () => {
  const finish = pending("run_system_command_cmd");
  await type(">empty");
  for (let i = 0; i < 4; i++) await press("Enter");
  expect(argsOf("run_system_command_cmd")).toHaveLength(1);
  await finish();
});

test("a clipboard entry that is still being copied is not copied again", async () => {
  const finish = pending("copy_clipboard_item_cmd");
  await type("@c");
  await press("Enter");
  await press("Enter");
  await press("c", { ctrlKey: true });
  expect(argsOf("copy_clipboard_item_cmd")).toHaveLength(1);
  await finish();
});

test("a held Enter opens nothing", async () => {
  await type("a");
  await press("Enter", { repeat: true });
  expect(argsOf("launch_app")).toEqual([]);
});

// A click in the preview or the footer leaves the focus on the body.
describe("with the focus outside the search bar", () => {
  const pressOutside = (key: string, init?: KeyboardEventInit) => press(key, init, document.body);

  test("arrows move the selection and bring the focus back", async () => {
    await type("a");
    input().blur();
    const event = await pressOutside("ArrowDown");
    expect(active()).toBe("Beta");
    expect(event.defaultPrevented).toBe(true);
    expect(document.activeElement).toBe(input());
  });

  test("a letter goes to the search bar", async () => {
    await type("a");
    input().blur();
    const event = await pressOutside("b");
    // The browser then types it into the element that has the focus.
    expect(document.activeElement).toBe(input());
    expect(event.defaultPrevented).toBe(false);
  });

  test("Enter opens the selected item once", async () => {
    await type("a");
    input().blur();
    await pressOutside("Enter");
    expect(argsOf("launch_app")).toEqual([{ path: "C:\\Alpha.exe" }]);
  });

  test("Esc hides the launcher", async () => {
    await type("a");
    input().blur();
    await pressOutside("Escape");
    expect(hide).toHaveBeenCalledOnce();
    expect(collapsed()).toBe(true);
  });

  test("Ctrl+C copies selected preview text, else the entry", async () => {
    await type("@c");
    input().blur();
    getSelection()!.selectAllChildren(document.querySelector(".preview-text")!);
    await pressOutside("Control", { ctrlKey: true });
    expect(document.activeElement).toBe(document.body);
    expect((await pressOutside("c", { ctrlKey: true })).defaultPrevented).toBe(false);
    expect(argsOf("copy_clipboard_item_cmd")).toEqual([]);

    getSelection()!.removeAllRanges();
    await pressOutside("c", { ctrlKey: true });
    expect(argsOf("copy_clipboard_item_cmd")).toEqual([{ entryId: "clip-1" }]);
  });

  test("PageUp and PageDown stay with the preview, Ctrl+Insert with its selected text", async () => {
    await type("@c");
    input().blur();
    getSelection()!.selectAllChildren(document.querySelector(".preview-text")!);
    for (const [key, init] of [["PageDown", {}], ["PageUp", {}], ["Insert", { ctrlKey: true }]] as const) {
      expect((await pressOutside(key, init)).defaultPrevented).toBe(false);
      expect([key, document.activeElement]).toEqual([key, document.body]);
    }
    getSelection()!.removeAllRanges();
  });

  test("Enter and Space on the Delete button stay with the button", async () => {
    await type("@c");
    const button = document.getElementById("clipboard-delete-btn")!;
    button.focus();
    for (const key of ["Enter", " "]) {
      expect((await press(key, {}, button)).defaultPrevented).toBe(false);
      expect(document.activeElement).toBe(button);
    }
    expect(argsOf("copy_clipboard_item_cmd")).toEqual([]);
  });
});

test.each(["", "zzzzzz"])("Tab with no results for %j keeps the focus", async (query) => {
  await type(query);
  expect((await press("Tab")).defaultPrevented).toBe(true);
  expect((await press("Tab", { shiftKey: true })).defaultPrevented).toBe(true);
});

test("a launched app ranks first among short-query matches", async () => {
  await type("a");
  expect(titles()).toEqual(["Alpha", "Beta", "Gamma"]);
  await press("ArrowUp");
  await press("Enter");
  await type("a");
  expect(titles()).toEqual(["Gamma", "Alpha", "Beta"]);
});

test("Ctrl+D in @c removes the selected entry", async () => {
  await type("@c");
  await press("d", { ctrlKey: true });
  expect(argsOf("delete_clipboard_item_cmd")).toEqual([{ entryId: "clip-1" }]);
  expect(titles()).toEqual(["second"]);
});

test.each([
  ["@c note", "search_clipboard_cmd", "note"],
  ["@d src", "search_folders_cmd", "src"],
  ["@f !log", "search_files_cmd", "!log"],
])("%s is dispatched to %s", async (query, cmd, want) => {
  const found = { items: [], scanning: false };
  mockBackend({ ...backend, search_folders_cmd: found, search_files_cmd: found });
  await type(query);
  expect(argsOf(cmd)).toEqual([{ query: want }]);
});

test.each(["gamma", "gama", "g"])("app query %s finds Gamma", async (query) => {
  await type(query);
  expect(titles()).toContain("Gamma");
});

describe("a query typed with separate accents", () => {
  test.each(["Máy tính", "máy", "á"])("finds the app: %s", async (query) => {
    mockBackend({ ...backend, fetch_apps: [...apps, { ...apps[0], name: "Máy tính" }] });
    navigateTo("search");
    await flush();
    await type(query.normalize("NFD"));
    expect(titles()).toEqual(["Máy tính"]);
  });

  test("finds the system command", async () => {
    await press("s", { ctrlKey: true });
    await chooseLanguage("vi");
    await press("Escape", {}, document);
    await type(">khóa".normalize("NFD"));
    const found = titles();
    await press("s", { ctrlKey: true });
    await chooseLanguage("en");
    await press("Escape", {}, document);
    expect(found).toEqual(["Khóa máy"]);
  });

  test("reaches the backend composed", async () => {
    mockBackend({ ...backend, search_files_cmd: { items: [], scanning: false } });
    await type("@f báo cáo".normalize("NFD"));
    expect(argsOf("search_files_cmd")).toEqual([{ query: "báo cáo".normalize("NFC") }]);
  });
});

test("clipboard content is rendered as text, not HTML", async () => {
  const name = '<b id="pwn">hi</b>';
  mockBackend({ ...backend, search_clipboard_cmd: [clip("x", name)] });
  await type("@c");
  expect(document.getElementById("pwn")).toBeNull();
  expect(titles()).toEqual([name]);
});

test("an empty query shows only the search bar and Enter launches nothing", async () => {
  expect(collapsed()).toBe(true);
  expect(titles()).toEqual([]);
  await press("Enter");
  expect(argsOf("launch_app")).toEqual([]);
});

test("typing expands the panel and clearing collapses it at once", async () => {
  await type("a");
  expect(collapsed()).toBe(false);
  input().value = "";
  input().dispatchEvent(new Event("input"));
  expect(collapsed()).toBe(true);
  expect(titles()).toEqual([]);
});

test("a bare prefix expands the panel", async () => {
  await type("@c");
  expect(collapsed()).toBe(false);
  expect(titles()).toEqual(["first", "second"]);
});

test("losing focus resets and hides the launcher", async () => {
  await type("a");
  await focusChanged({ payload: false });
  expect(hide).toHaveBeenCalledOnce();
  expect(input().value).toBe("");
  expect(collapsed()).toBe(true);
});

test("a focus loss reported while the window still has the focus does not hide", async () => {
  await type("notepad");
  isFocused.mockResolvedValueOnce(true);
  focusChanged({ payload: false });
  await flush();
  expect(hide).not.toHaveBeenCalled();
  expect(input().value).toBe("notepad");
});

test("losing focus in settings does not hide", async () => {
  await press("s", { ctrlKey: true });
  await focusChanged({ payload: false });
  expect(hide).not.toHaveBeenCalled();
  await press("Escape", {}, document.body);
});

test("a click outside the launcher hides it, a click inside does not", () => {
  input().dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
  expect(hide).not.toHaveBeenCalled();
  document.body.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
  expect(hide).toHaveBeenCalledOnce();
});

test("a search finishing after Settings opens leaves Settings full height", async () => {
  let answer: (value: unknown) => void = () => {};
  mockBackend({
    ...backend,
    search_clipboard_cmd: new Promise((resolve) => (answer = resolve)),
  });
  await type("@c");
  await press("s", { ctrlKey: true });
  answer([clip("clip-9", "late")]);
  await flush();
  expect(collapsed()).toBe(false);
  await press("Escape", {}, document.body);
});

test("a search from a replaced view cannot fill the closed panel", async () => {
  let answer: (value: unknown) => void = () => {};
  mockBackend({
    ...backend,
    search_clipboard_cmd: new Promise((resolve) => (answer = resolve)),
  });
  await type("@c");
  await press("s", { ctrlKey: true });
  await press("Escape", {}, document.body);
  answer([clip("clip-9", "late")]);
  await flush();
  await press("Enter");
  expect(titles()).not.toContain("late");
  expect(argsOf("copy_clipboard_item_cmd")).toEqual([]);
});

test("a slow startup of a replaced view cannot fill the closed panel", async () => {
  let answer: (value: unknown) => void = () => {};
  mockBackend({
    ...backend,
    fetch_apps: new Promise((resolve) => (answer = resolve)),
  });
  navigateTo("search");
  input().value = "a";
  mockBackend(backend);
  navigateTo("search");
  await flush();
  answer(apps);
  await flush();
  await press("Enter");
  expect(titles()).toEqual([]);
  expect(argsOf("launch_app")).toEqual([]);
});
