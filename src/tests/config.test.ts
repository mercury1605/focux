// @vitest-environment jsdom
import { beforeEach, expect, test } from "vitest";
import { invoke, mockBackend } from "./setup";

const {
  DEFAULT_CONFIG,
  eventMatchesShortcut,
  parseConfigJson,
  saveConfig,
  initConfigStorage,
  loadConfig,
  normalizeConfig,
} = await import("../services/config");
const { getCurrentLanguage, t } = await import("../services/i18n");

type Sections = Record<string, Record<string, unknown>>;
const normalize = (value: unknown) =>
  normalizeConfig(value as never) as unknown as Sections;

beforeEach(() => {
  localStorage.clear();
  mockBackend({ save_config_json_cmd: true });
});

test.each([
  ["advanced", "language", "fr", "en"],
  ["advanced", "language", "toString", "en"],
  ["advanced", "indexDepth", "abc", 6],
  ["advanced", "indexLimit", null, 25000],
  ["advanced", "launchWithWindows", "yes", false],
  ["shortcut", "openSettingsShortcut", "<img src=x>", "Ctrl+S"],
])("invalid %s.%s = %j falls back to default", (section, key, bad, want) => {
  expect(normalize({ [section]: { [key]: bad } })[section][key]).toBe(want);
});

test.each([
  ["advanced", "indexDepth", 0, 1],
  ["advanced", "indexDepth", 2.6, 3],
  ["advanced", "indexLimit", 1, 2000],
  ["advanced", "indexLimit", 1e9, 200000],
])("out of range %s.%s = %j is clamped", (section, key, value, want) => {
  expect(normalize({ [section]: { [key]: value } })[section][key]).toBe(want);
});

test.each([
  ["advanced", "language", "vi"],
  ["advanced", "launchWithWindows", true],
  ["shortcut", "openSettingsShortcut", "Ctrl+,"],
])("valid %s.%s = %j is kept", (section, key, value) => {
  expect(normalize({ [section]: { [key]: value } })[section][key]).toBe(value);
});

test("removed startupResolution in an old config is dropped", () => {
  expect(normalize({ advanced: { startupResolution: "800x600" } })).toEqual(
    DEFAULT_CONFIG,
  );
});

test("an old config with theme and background loads without them", () => {
  const old = {
    appearance: { theme: "sky", textRed: 0.2 },
    advanced: { language: "vi", indexDepth: 9, backgroundImageDataUrl: "data:x", appFontFamily: "F" },
    shortcut: { openSettingsShortcut: "Alt+S" },
  };
  expect(normalizeConfig(old as never)).toEqual({
    advanced: { ...DEFAULT_CONFIG.advanced, language: "vi", indexDepth: 9 },
    shortcut: { openSettingsShortcut: "Alt+S" },
  });
});

test.each([[null], ["text"], [5], [{ advanced: null }]])(
  "non-config JSON %j gives defaults",
  (value) => {
    expect(normalize(value)).toEqual(DEFAULT_CONFIG);
  },
);

test("importing an unknown language keeps the UI translatable", async () => {
  await saveConfig(parseConfigJson('{"advanced":{"language":"fr"}}'));
  expect(t("settings.title", getCurrentLanguage())).toBe("Settings");
  const saved = invoke.mock.calls.find(([c]) => c === "save_config_json_cmd")!;
  expect(JSON.parse(saved[1].configJson).advanced.language).toBe("en");
});

test("malformed import throws without saving", () => {
  expect(() => parseConfigJson("{")).toThrow(SyntaxError);
  expect(invoke).not.toHaveBeenCalled();
});

test("startup prefers the config file", async () => {
  localStorage.setItem("focux_config_v1", '{"advanced":{"indexDepth":4}}');
  mockBackend({ load_config_json_cmd: '{"advanced":{"indexDepth":9}}' });
  await initConfigStorage();
  expect(loadConfig().advanced.indexDepth).toBe(9);
});

test("startup falls back to localStorage when the file is corrupt", async () => {
  localStorage.setItem("focux_config_v1", '{"advanced":{"indexDepth":4}}');
  mockBackend({ load_config_json_cmd: "{oops" });
  await initConfigStorage();
  expect(loadConfig().advanced.indexDepth).toBe(4);
});

test.each<[string, KeyboardEventInit, boolean]>([
  ["Ctrl+S", { ctrlKey: true, key: "S" }, true],
  ["Ctrl+S", { ctrlKey: true, altKey: true, key: "s" }, false],
  ["Alt+S", { altKey: true, key: "s" }, true],
  ["Alt+S", { ctrlKey: true, key: "s" }, false],
  ["Ctrl+,", { ctrlKey: true, key: "," }, true],
  ["Ctrl+X", { ctrlKey: true, key: "x" }, false],
])("shortcut %s vs %j matches: %s", (shortcut, init, want) => {
  const event = new KeyboardEvent("keydown", init);
  expect(eventMatchesShortcut(event, shortcut)).toBe(want);
});
