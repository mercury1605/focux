// src/main.ts
import "./styles/main.css";
import "./styles/search.css";
import "./styles/content.css";
import "./styles/footer.css";
import "./styles/settings.css";
import "./styles/frame.css";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  WINDOW_RESIZABLE,
  SEARCH_BAR_HEIGHT,
  RESULTS_WIDTH_PERCENT,
  PREVIEW_WIDTH_PERCENT,
} from "./utils/constants";
import { getSearchView, initSearchLogic, resetSearchUI } from "./views/searchView";
import { getSettingsView, initSettingsLogic } from "./views/settingsView";
import {
  eventMatchesShortcut,
  initConfigStorage,
  loadConfig,
} from "./services/config";
import {
  setFolderIndexOptions,
  setLaunchWithWindows,
  setTrayLabels,
} from "./services/commands";
import { t } from "./services/i18n";
import { autoUpdate, listenForFailedUpdate } from "./services/updates";

const appWindow = getCurrentWindow();
// Chỉ lấy container duy nhất còn tồn tại trong index.html
const appContainer = document.getElementById("app-container") as HTMLElement;
let currentView: "search" | "settings" = "search";

// --- 1. SETUP CSS VARIABLES ---
void appWindow.setResizable(WINDOW_RESIZABLE);

// Set CSS variables thẳng vào appContainer (hoặc document.documentElement)
appContainer.style.setProperty("--search-bar-height", `${SEARCH_BAR_HEIGHT}px`);
appContainer.style.setProperty(
  "--results-width-percent",
  `${RESULTS_WIDTH_PERCENT}%`,
);
appContainer.style.setProperty(
  "--preview-width-percent",
  `${PREVIEW_WIDTH_PERCENT}%`,
);

// --- 2. SETUP ROUTER (CHUYỂN TRANG) ---
export function navigateTo(view: "search" | "settings") {
  currentView = view;
  if (view === "search") {
    appContainer.innerHTML = getSearchView();
    // Báo cho searchView biết là HTML đã load xong, có thể bắt sự kiện được rồi
    initSearchLogic(navigateTo);
  } else if (view === "settings") {
    appContainer.innerHTML = getSettingsView();
    initSettingsLogic(navigateTo);
  }
}

document.addEventListener("keydown", (e) => {
  const cfg = loadConfig();
  if (eventMatchesShortcut(e, cfg.shortcut.openSettingsShortcut)) {
    e.preventDefault();
    if (currentView !== "settings") {
      navigateTo("settings");
    }
  } else if (e.key === "Escape" && currentView === "settings") {
    e.preventDefault();
    // Leaving the field applies a number that is still being typed.
    (document.activeElement as HTMLElement | null)?.blur();
    navigateTo("search");
  } else if (currentView === "search") {
    redirectToSearchBar(e);
  }
});

// The search bar handles all keys of the search view, but a click in the preview or the footer takes
// the focus away. Give it the focus and the key; the browser then types a letter into it by itself.
function redirectToSearchBar(e: KeyboardEvent) {
  const searchInput = document.getElementById("search-bar");
  if (!searchInput || e.target === searchInput) return;
  // Moving the focus drops the text selected in the preview, so not on the Ctrl of a Ctrl+C.
  if (["Control", "Shift", "Alt", "Meta"].includes(e.key)) return;
  if (e.ctrlKey && ["c", "insert"].includes(e.key.toLowerCase()) && getSelection()?.toString()) return;
  // These scroll the preview that was clicked.
  if (["PageUp", "PageDown"].includes(e.key)) return;
  // These press the focused button.
  if (e.target instanceof HTMLButtonElement && ["Enter", " "].includes(e.key)) return;

  searchInput.focus();
  if (!searchInput.dispatchEvent(new KeyboardEvent("keydown", e))) e.preventDefault();
}

// --- 3. GLOBAL WINDOW FOCUS LOGIC ---
// Settings stays open (its file dialogs take the focus away); only the global shortcut hides it.
function dismiss() {
  if (currentView !== "search") return;
  resetSearchUI();
  void appWindow.hide();
}

// The window is larger than the launcher: a click on the transparent rest dismisses it.
document.addEventListener("mousedown", (e) => {
  if (!(e.target as Element).closest("#app-container")) dismiss();
});

appWindow.onFocusChanged(async ({ payload: focused }) => {
  if (focused) {
    // Khi app hiện lên, tìm xem có thanh search không thì focus vào
    const searchInput = document.getElementById(
      "search-bar",
    ) as HTMLInputElement | null;
    if (searchInput) searchInput.focus();
    if (started) void autoUpdate();
  } else if (!(await appWindow.isFocused())) {
    // Restoring a minimized window reports short focus losses while it keeps the focus.
    dismiss();
  }
});

// --- 4. KHỞI ĐỘNG APP ---
async function bootstrap() {
  // Always render UI first to avoid blank screen when optional startup steps fail.
  navigateTo("search");

  try {
    const cfg = await initConfigStorage();
    await setTrayLabels({ open: t("tray.open"), update: t("updates.restart"), exit: t("tray.exit") });
    try {
      await setFolderIndexOptions(
        cfg.advanced.indexDepth,
        cfg.advanced.indexLimit,
      );
    } catch (e) {
      console.warn("Failed to apply folder index options:", e);
    }

    try {
      await setLaunchWithWindows(cfg.advanced.launchWithWindows);
    } catch (e) {
      console.warn("Failed to apply launch-with-windows:", e);
    }
  } catch (e) {
    console.error("Bootstrap failed:", e);
  }
}

// Until the config is loaded, updates could be set to Manual without this page knowing it.
let started = false;
listenForFailedUpdate();
void bootstrap().then(() => {
  started = true;
  return autoUpdate();
});
