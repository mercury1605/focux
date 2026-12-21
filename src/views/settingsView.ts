// src/views/settingsView.ts
import {
  AppConfig,
  applyConfigToUI,
  exportConfigJson,
  importConfigJson,
  loadConfig,
  saveConfig,
} from "../services/config";
import { t } from "../services/i18n";
import { showToast } from "../utils/html";
import {
  getLaunchWithWindows,
  setFolderIndexOptions,
  setLaunchWithWindows,
} from "../services/commands";

export function getSettingsView(): string {
  const cfg = loadConfig();
  const lang = cfg.advanced.language;

  return `
    <div id="app" class="settings-root">
      <div class="settings-header">
        <div>
          <div class="settings-title">${t("settings.title", lang)}</div>
          <div class="settings-subtitle">${t("settings.subtitle", lang)}</div>
        </div>
        <div class="settings-actions-top">
          <button id="settings-save-btn" class="settings-action-btn primary" type="button">${t("settings.save", lang)}</button>
          <button id="settings-back-btn" class="settings-action-btn" type="button">${t("settings.back", lang)}</button>
        </div>
      </div>

      <div class="settings-tabs" role="tablist">
        <button class="settings-tab active" type="button" role="tab" aria-selected="true" aria-controls="settings-tab-advanced" data-tab="advanced">${t("settings.tab.advanced", lang)}</button>
        <button class="settings-tab" type="button" role="tab" aria-selected="false" aria-controls="settings-tab-shortcut" data-tab="shortcut">${t("settings.tab.shortcut", lang)}</button>
      </div>

      <div class="settings-panel active" id="settings-tab-advanced" role="tabpanel">
        <div class="settings-row settings-actions-row">
          <label>${t("settings.configFile", lang)}</label>
          <div class="settings-inline-actions">
            <button id="export-config-btn" class="settings-action-btn" type="button">${t("settings.exportConfig", lang)}</button>
            <label for="import-config-file" class="settings-action-btn">${t("settings.importConfig", lang)}</label>
            <input id="import-config-file" type="file" accept=".json,application/json" class="settings-import-hidden" />
          </div>
          <span></span>
        </div>

        <div class="settings-row">
          <label for="index-depth">${t("settings.indexDepth", lang)}</label>
          <input id="index-depth" type="number" min="1" max="20" step="1" value="${cfg.advanced.indexDepth}" />
        </div>

        <div class="settings-row">
          <label for="index-limit">${t("settings.indexLimit", lang)}</label>
          <input id="index-limit" type="number" min="2000" max="200000" step="1000" value="${cfg.advanced.indexLimit}" />
        </div>

        <div class="settings-row">
          <label for="language-select">${t("settings.language", lang)}</label>
          <select id="language-select">
            <option value="en" ${cfg.advanced.language === "en" ? "selected" : ""}>${t("settings.lang.en", lang)}</option>
            <option value="vi" ${cfg.advanced.language === "vi" ? "selected" : ""}>${t("settings.lang.vi", lang)}</option>
          </select>
        </div>

        <div class="settings-row settings-checkbox-row">
          <label for="launch-with-windows">${t("settings.launchWithWindows", lang)}</label>
          <input id="launch-with-windows" type="checkbox" ${cfg.advanced.launchWithWindows ? "checked" : ""} />
        </div>

        <div class="settings-row">
          <label for="open-settings-shortcut">${t("settings.openSettingsShortcut", lang)}</label>
          <select id="open-settings-shortcut">
            <option value="Ctrl+S" ${cfg.shortcut.openSettingsShortcut === "Ctrl+S" ? "selected" : ""}>Ctrl + S</option>
            <option value="Alt+S" ${cfg.shortcut.openSettingsShortcut === "Alt+S" ? "selected" : ""}>Alt + S</option>
            <option value="Ctrl+," ${cfg.shortcut.openSettingsShortcut === "Ctrl+," ? "selected" : ""}>Ctrl + ,</option>
          </select>
        </div>
      </div>

      <div class="settings-panel" id="settings-tab-shortcut" role="tabpanel">
        <div class="shortcut-guide-item">
          <div class="shortcut-key">Alt + Space</div>
          <div class="shortcut-desc">${t("shortcut.toggleLauncher", lang)}</div>
        </div>
        <div class="shortcut-guide-item">
          <div class="shortcut-key">${cfg.shortcut.openSettingsShortcut}</div>
          <div class="shortcut-desc">${t("shortcut.openSettings", lang)}</div>
        </div>
        <div class="shortcut-guide-item">
          <div class="shortcut-key">Tab / Shift + Tab</div>
          <div class="shortcut-desc">${t("shortcut.moveSelection", lang)}</div>
        </div>
        <div class="shortcut-guide-item">
          <div class="shortcut-key">Enter</div>
          <div class="shortcut-desc">${t("shortcut.openSelected", lang)}</div>
        </div>
        <div class="shortcut-guide-item">
          <div class="shortcut-key">Ctrl + D</div>
          <div class="shortcut-desc">${t("shortcut.deleteClipboard", lang)}</div>
        </div>
        <div class="shortcut-guide-item">
          <div class="shortcut-key">Esc</div>
          <div class="shortcut-desc">${t("shortcut.hideLauncher", lang)}</div>
        </div>
      </div>

    </div>
  `;
}

function getNumberInputValue(id: string, fallback: number): number {
  const el = document.getElementById(id) as HTMLInputElement | null;
  if (!el) return fallback;
  const v = Number(el.value);
  return Number.isFinite(v) ? v : fallback;
}

function collectConfigFromForm(previous: AppConfig): AppConfig {
  const openSettingsShortcut =
    (
      document.getElementById(
        "open-settings-shortcut",
      ) as HTMLSelectElement | null
    )?.value ?? previous.shortcut.openSettingsShortcut;

  const language =
    ((document.getElementById("language-select") as HTMLSelectElement | null)
      ?.value as AppConfig["advanced"]["language"]) ??
    previous.advanced.language;

  return {
    appearance: previous.appearance,
    advanced: {
      backgroundImageDataUrl: previous.advanced.backgroundImageDataUrl,
      backgroundImageAsset: previous.advanced.backgroundImageAsset,
      appFontDataUrl: previous.advanced.appFontDataUrl,
      appFontAsset: previous.advanced.appFontAsset,
      appFontFamily: previous.advanced.appFontFamily,
      backgroundBlur: previous.advanced.backgroundBlur,
      backgroundOpacity: previous.advanced.backgroundOpacity,
      indexDepth: getNumberInputValue(
        "index-depth",
        previous.advanced.indexDepth,
      ),
      indexLimit: getNumberInputValue(
        "index-limit",
        previous.advanced.indexLimit,
      ),
      language,
      launchWithWindows:
        (
          document.getElementById(
            "launch-with-windows",
          ) as HTMLInputElement | null
        )?.checked ?? previous.advanced.launchWithWindows,
    },
    shortcut: {
      openSettingsShortcut,
    },
  };
}

export function initSettingsLogic(
  navigate: (view: "search" | "settings") => void,
) {
  let working = loadConfig();

  void (async () => {
    const isEnabled = await getLaunchWithWindows();
    working = {
      ...working,
      advanced: {
        ...working.advanced,
        launchWithWindows: isEnabled,
      },
    };

    const launchCheckbox = document.getElementById(
      "launch-with-windows",
    ) as HTMLInputElement | null;
    if (launchCheckbox) {
      launchCheckbox.checked = isEnabled;
    }
  })();

  const tabButtons = Array.from(document.querySelectorAll(".settings-tab"));
  const tabPanels = Array.from(document.querySelectorAll(".settings-panel"));

  tabButtons.forEach((btn) => {
    btn.addEventListener("click", () => {
      const tab = (btn as HTMLElement).dataset.tab;
      tabButtons.forEach((b) => {
        b.classList.toggle("active", b === btn);
        b.setAttribute("aria-selected", String(b === btn));
      });

      tabPanels.forEach((panel) => {
        panel.classList.toggle("active", panel.id === `settings-tab-${tab}`);
      });
    });
  });

  const languageSelect = document.getElementById(
    "language-select",
  ) as HTMLSelectElement | null;
  languageSelect?.addEventListener("change", async () => {
    working = collectConfigFromForm(working);
    await saveConfig(working);
    navigate("settings");
  });

  document
    .getElementById("export-config-btn")
    ?.addEventListener("click", () => {
      const json = exportConfigJson();
      const blob = new Blob([json], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "focux.config.json";
      a.click();
      URL.revokeObjectURL(url);
    });

  const importInput = document.getElementById(
    "import-config-file",
  ) as HTMLInputElement | null;
  importInput?.addEventListener("change", () => {
    const file = importInput.files?.[0];
    if (!file) return;

    void (async () => {
      const text = await file.text();
      working = await importConfigJson(text);
      applyConfigToUI(working);
      navigate("settings");
    })();
  });

  document
    .getElementById("settings-save-btn")
    ?.addEventListener("click", async () => {
      working = collectConfigFromForm(working);
      await saveConfig(working);
      applyConfigToUI(working);
      await setFolderIndexOptions(
        working.advanced.indexDepth,
        working.advanced.indexLimit,
      );
      const applied = await setLaunchWithWindows(
        working.advanced.launchWithWindows,
      );
      working = {
        ...working,
        advanced: {
          ...working.advanced,
          launchWithWindows: applied,
        },
      };
      await saveConfig(working);
      showToast(t("settings.saved", working.advanced.language));
    });

  document
    .getElementById("settings-back-btn")
    ?.addEventListener("click", () => {
      navigate("search");
    });
}
