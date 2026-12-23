import { loadConfigJson, saveConfigJson } from "./commands";

export type LanguageCode = "en" | "vi";

export interface AppConfig {
  advanced: {
    indexDepth: number;
    indexLimit: number;
    launchWithWindows: boolean;
    autoUpdate: boolean;
    language: LanguageCode;
  };
  shortcut: {
    openSettingsShortcut: string;
  };
}

const CONFIG_KEY = "focux_config_v1";
let currentConfig: AppConfig;

export const DEFAULT_CONFIG: AppConfig = {
  advanced: {
    indexDepth: 6,
    indexLimit: 25000,
    launchWithWindows: false,
    autoUpdate: true,
    language: "en",
  },
  shortcut: {
    openSettingsShortcut: "Ctrl+S",
  },
};

// Config files are user-editable and importable, so no field can be trusted to have its type.
function num(v: unknown, fallback: number, min = 0, max = 1): number {
  return typeof v === "number" && Number.isFinite(v)
    ? Math.max(min, Math.min(max, v))
    : fallback;
}

function oneOf<T extends string>(v: unknown, allowed: T[], fallback: T): T {
  return allowed.includes(v as T) ? (v as T) : fallback;
}

export function normalizeConfig(partial?: Partial<AppConfig> | null): AppConfig {
  const { advanced: dv, shortcut: ds } = DEFAULT_CONFIG;
  const v = { ...dv, ...partial?.advanced };
  const s = { ...ds, ...partial?.shortcut };

  return {
    advanced: {
      indexDepth: Math.round(num(v.indexDepth, dv.indexDepth, 1, 20)),
      indexLimit: Math.round(num(v.indexLimit, dv.indexLimit, 2000, 200000)),
      launchWithWindows:
        typeof v.launchWithWindows === "boolean"
          ? v.launchWithWindows
          : dv.launchWithWindows,
      autoUpdate: typeof v.autoUpdate === "boolean" ? v.autoUpdate : dv.autoUpdate,
      language: oneOf(v.language, ["en", "vi"], dv.language),
    },
    shortcut: {
      openSettingsShortcut: oneOf(
        s.openSettingsShortcut,
        ["Ctrl+S", "Alt+S", "Ctrl+,"],
        ds.openSettingsShortcut,
      ),
    },
  };
}

function decodeBase64(input: string): string {
  try {
    return decodeURIComponent(escape(atob(input)));
  } catch {
    return atob(input);
  }
}

export async function initConfigStorage(): Promise<AppConfig> {
  try {
    const rawFromFile = await loadConfigJson();
    if (rawFromFile) {
      const parsed = JSON.parse(rawFromFile) as Partial<AppConfig>;
      currentConfig = normalizeConfig(parsed);
      localStorage.setItem(CONFIG_KEY, JSON.stringify(currentConfig));
      return currentConfig;
    }
  } catch {
    // Fallback below
  }

  try {
    const rawLocal = localStorage.getItem(CONFIG_KEY);
    if (rawLocal) {
      const parsed = JSON.parse(rawLocal) as Partial<AppConfig>;
      currentConfig = normalizeConfig(parsed);
      await saveConfig(currentConfig);
      return currentConfig;
    }
  } catch {
    // fallback to default
  }

  currentConfig = normalizeConfig(DEFAULT_CONFIG);
  await saveConfig(currentConfig);
  return currentConfig;
}

export function loadConfig(): AppConfig {
  if (!currentConfig) {
    currentConfig = normalizeConfig(DEFAULT_CONFIG);
  }
  return currentConfig;
}

export async function saveConfig(config: AppConfig): Promise<void> {
  currentConfig = normalizeConfig(config);
  const json = JSON.stringify(currentConfig, null, 2);
  localStorage.setItem(CONFIG_KEY, JSON.stringify(currentConfig));
  await saveConfigJson(json);
}

/** Throws when the text is not JSON or has no Focux setting in it: defaults would replace every setting. */
export function parseConfigJson(jsonContent: string): AppConfig {
  const parsed = JSON.parse(jsonContent) as Partial<AppConfig> | null;
  const found = { ...parsed?.advanced, ...parsed?.shortcut };
  const known = { ...DEFAULT_CONFIG.advanced, ...DEFAULT_CONFIG.shortcut };
  if (!Object.keys(known).some((key) => key in found)) throw new Error("not a Focux config");
  return normalizeConfig(parsed);
}

export function exportConfigJson(): string {
  return JSON.stringify(loadConfig(), null, 2);
}

export function base64JsonToText(base64: string): string {
  return decodeBase64(base64);
}

export function eventMatchesShortcut(
  e: KeyboardEvent,
  shortcut: string,
): boolean {
  const value = shortcut.toLowerCase().replace(/\s+/g, "");

  if (value === "ctrl+s") {
    return e.ctrlKey && !e.altKey && e.key.toLowerCase() === "s";
  }

  if (value === "alt+s") {
    return !e.ctrlKey && e.altKey && e.key.toLowerCase() === "s";
  }

  if (value === "ctrl+,") {
    return e.ctrlKey && !e.altKey && e.key === ",";
  }

  return false;
}
