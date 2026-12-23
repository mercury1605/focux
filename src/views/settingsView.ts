// src/views/settingsView.ts
import {
  AppConfig,
  DEFAULT_CONFIG,
  exportConfigJson,
  loadConfig,
  parseConfigJson,
  saveConfig,
} from "../services/config";
import { t } from "../services/i18n";
import { RELEASE_NOTES, renderNotes } from "../releaseNotes";
import { showToast } from "../utils/html";
import {
  exportConfig,
  getLaunchWithWindows,
  setFolderIndexOptions,
  setLaunchWithWindows,
  setTrayLabels,
} from "../services/commands";
import {
  announceUpdate,
  autoUpdate,
  checkForUpdate,
  isUpdateReady,
  restartToUpdate,
  whenChecked,
} from "../services/updates";

const CONFIRM_WINDOW_MS = 3000;

export function getSettingsView(): string {
  const cfg = loadConfig();
  const lang = cfg.advanced.language;

  return `
    <div id="app" class="settings-root">
      <div class="settings-header">
        <div class="settings-title">${t("settings.title", lang)}</div>
        <div class="settings-actions-top">
          <button id="settings-reset-btn" class="settings-action-btn" type="button">${t("settings.reset", lang)}</button>
          <button id="settings-back-btn" class="settings-action-btn" type="button">${t("settings.back", lang)}</button>
        </div>
      </div>

      <div class="settings-tabs" role="tablist">
        <button class="settings-tab active" type="button" role="tab" aria-selected="true" aria-controls="settings-tab-advanced" data-tab="advanced">${t("settings.tab.advanced", lang)}</button>
        <button class="settings-tab" type="button" role="tab" aria-selected="false" aria-controls="settings-tab-shortcut" data-tab="shortcut">${t("settings.tab.shortcut", lang)}</button>
        <button class="settings-tab" type="button" role="tab" aria-selected="false" aria-controls="settings-tab-notes" data-tab="notes">${t("settings.tab.notes", lang)}</button>
      </div>

      <div class="settings-panel active" id="settings-tab-advanced" role="tabpanel">
        <div class="settings-row settings-actions-row">
          <label>${t("settings.configFile", lang)}</label>
          <div class="settings-inline-actions">
            <button id="export-config-btn" class="settings-action-btn" type="button">${t("settings.exportConfig", lang)}</button>
            <button id="import-config-btn" class="settings-action-btn" type="button">${t("settings.importConfig", lang)}</button>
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
          <label for="auto-update">${t("updates.label", lang)}</label>
          <div class="settings-inline-actions">
            <select id="auto-update">
              <option value="auto" ${cfg.advanced.autoUpdate ? "selected" : ""}>${t("updates.auto", lang)}</option>
              <option value="manual" ${cfg.advanced.autoUpdate ? "" : "selected"}>${t("updates.manual", lang)}</option>
            </select>
            <button id="update-btn" class="settings-action-btn" type="button"></button>
          </div>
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
          <div class="shortcut-key" id="settings-shortcut-key">${cfg.shortcut.openSettingsShortcut}</div>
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

      <div class="settings-panel release-notes" id="settings-tab-notes" role="tabpanel" tabindex="0">
        ${renderNotes(RELEASE_NOTES[lang])}
      </div>

    </div>
  `;
}

const field = <T extends HTMLElement = HTMLInputElement>(id: string) =>
  document.getElementById(id) as T;

function collectConfigFromForm(): AppConfig {
  const { advanced } = loadConfig();
  // An empty field has no number: keep the value in use.
  const number = (id: string, fallback: number) => {
    const value = field(id).valueAsNumber;
    return Number.isNaN(value) ? fallback : value;
  };

  return {
    advanced: {
      indexDepth: number("index-depth", advanced.indexDepth),
      indexLimit: number("index-limit", advanced.indexLimit),
      language: field<HTMLSelectElement>("language-select")
        .value as AppConfig["advanced"]["language"],
      launchWithWindows: field("launch-with-windows").checked,
      autoUpdate: field<HTMLSelectElement>("auto-update").value === "auto",
    },
    shortcut: {
      openSettingsShortcut: field<HTMLSelectElement>("open-settings-shortcut").value,
    },
  };
}

async function save(config: AppConfig) {
  try {
    await saveConfig(config);
  } catch (error) {
    console.error("Failed to save config:", error);
    showToast(t("settings.saveFailed"), "error");
  }
}

/** Puts the config in use into effect outside this page. */
async function applyConfig() {
  const { indexDepth, indexLimit, launchWithWindows } = loadConfig().advanced;
  await setTrayLabels({ open: t("tray.open"), update: t("updates.restart"), exit: t("tray.exit") });
  await setFolderIndexOptions(indexDepth, indexLimit);
  const applied = await setLaunchWithWindows(launchWithWindows);
  if (applied !== launchWithWindows) {
    // Read again: another setting can have changed in the meantime.
    const config = loadConfig();
    await save({ ...config, advanced: { ...config.advanced, launchWithWindows: applied } });
  }
}

export function initSettingsLogic(
  navigate: (view: "search" | "settings") => void,
) {
  const root = field("app");
  // Draws the page again with new values, unless the user has left it meanwhile.
  const redraw = (focusId: string) => {
    if (!root.isConnected) return;
    const tab = document.querySelector<HTMLElement>(".settings-tab.active")?.dataset.tab;
    navigate("settings");
    document.querySelector<HTMLElement>(`[data-tab="${tab}"]`)?.click();
    field(focusId).focus();
  };

  void getLaunchWithWindows().then((enabled) => {
    if (root.isConnected) field("launch-with-windows").checked = enabled;
  });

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

  // "change" fires when a number field is left or Enter is pressed, not per key: a new limit starts a new scan.
  for (const id of ["index-depth", "index-limit", "launch-with-windows", "open-settings-shortcut"]) {
    field(id).addEventListener("change", async () => {
      const saving = save(collectConfigFromForm());
      // Already in use at this point. Only this setting is shown again: another may be being edited.
      const { advanced, shortcut } = loadConfig();
      if (id === "index-depth") field(id).value = String(advanced.indexDepth);
      if (id === "index-limit") field(id).value = String(advanced.indexLimit);
      field("settings-shortcut-key").textContent = shortcut.openSettingsShortcut;
      await saving;
      await applyConfig();
      if (id === "launch-with-windows" && root.isConnected) {
        field(id).checked = loadConfig().advanced.launchWithWindows;
      }
    });
  }

  field("language-select").addEventListener("change", async () => {
    await save(collectConfigFromForm());
    await applyConfig();
    redraw("language-select");
  });

  let exporting = false;
  const updateBtn = field("update-btn");
  let checking = false;
  let offersRestart = isUpdateReady();
  let restartFrom = 0;
  const labelUpdateBtn = () => {
    if (checking) return;
    // The label can change under a press that was meant for "Check for updates".
    if (isUpdateReady() && !offersRestart) restartFrom = performance.now() + 1000;
    offersRestart = isUpdateReady();
    updateBtn.textContent = t(offersRestart ? "updates.restart" : "updates.check");
  };
  labelUpdateBtn();
  whenChecked(labelUpdateBtn);

  field("auto-update").addEventListener("change", async () => {
    await save(collectConfigFromForm());
    await autoUpdate();
  });

  // A held Enter or repeated clicks can go on after that second.
  updateBtn.addEventListener("keydown", (e) => {
    if (e.repeat) e.preventDefault();
  });
  updateBtn.addEventListener("click", async (e) => {
    if (checking || e.detail > 1 || performance.now() < restartFrom) return;
    if (offersRestart) return restartToUpdate();
    checking = true;
    updateBtn.textContent = t("updates.checking");
    try {
      await checkForUpdate();
      if (isUpdateReady()) await announceUpdate();
      else showToast(t("updates.upToDate"));
    } catch (error) {
      console.error("Update check failed:", error);
      showToast(t("updates.checkFailed"), "error");
    } finally {
      checking = false;
      labelUpdateBtn();
    }
  });

  field("export-config-btn").addEventListener("click", async () => {
    if (exporting) return;
    exporting = true;
    try {
      if (await exportConfig(exportConfigJson())) showToast(t("settings.exported"));
    } catch (error) {
      console.error("Failed to export config:", error);
      showToast(t("settings.exportFailed"), "error");
    } finally {
      exporting = false;
    }
  });

  const importInput = field("import-config-file");
  field("import-config-btn").addEventListener("click", () => importInput.click());
  importInput.addEventListener("change", async () => {
    const file = importInput.files?.[0];
    if (!file) return;
    importInput.value = ""; // so that the same file can be chosen again
    let config: AppConfig;
    try {
      config = parseConfigJson(await file.text());
    } catch (error) {
      console.error("Failed to import config:", error);
      showToast(t("settings.importFailed"), "error");
      return;
    }
    await save(config);
    await applyConfig();
    redraw("import-config-btn");
  });

  const resetBtn = field("settings-reset-btn");
  let armed: ReturnType<typeof setTimeout> | undefined;
  // A held Enter repeats the click; neither that nor a double-click may confirm.
  resetBtn.addEventListener("keydown", (e) => {
    if (e.repeat) e.preventDefault();
  });
  resetBtn.addEventListener("click", async (e) => {
    if (e.detail > 1) return;
    if (!armed) {
      resetBtn.textContent = t("settings.resetConfirm");
      armed = setTimeout(() => {
        armed = undefined;
        resetBtn.textContent = t("settings.reset");
      }, CONFIRM_WINDOW_MS);
      return;
    }
    clearTimeout(armed);
    armed = undefined;
    // Before saving, so that a failed save replaces it.
    showToast(t("settings.resetDone", DEFAULT_CONFIG.advanced.language));
    await save(DEFAULT_CONFIG);
    await applyConfig();
    redraw("settings-reset-btn");
  });

  field("settings-back-btn").addEventListener("click", () => navigate("search"));
}
