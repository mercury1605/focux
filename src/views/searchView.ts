// src/views/searchView.ts
import { getCurrentWindow } from "@tauri-apps/api/window";
import Fuse from "fuse.js";
import { setupSearchBar } from "../components/searchBar";
import { debounce } from "../utils/debounce";
import {
  AppInfo,
  copyClipboardItem,
  deleteClipboardItemFromSystem,
  fetchAppsFromSystem,
  FilePreview,
  getAppIconFromSystem,
  getFilePreviewFromSystem,
  launchApp,
  runSystemCommand,
  searchClipboardFromSystem,
  searchFilesFromSystem,
  searchFoldersFromSystem,
  type SearchResults,
} from "../services/commands";
import { clipboardTitle, iconFor, kindLabel, renderResultsList } from "../components/resultList";
import {
  CALC_PREFIX,
  CLIPBOARD_SEARCH_PREFIX,
  FILE_SEARCH_PREFIX,
  FOLDER_SEARCH_PREFIX,
  SYSTEM_SEARCH_PREFIX,
} from "../utils/constants";
import { escapeHtml, renderTips, showToast } from "../utils/html";
import { getCurrentLanguage, t } from "../services/i18n";
import { evaluate, formatResult } from "../utils/calc";
import { PIXEL_ART, PixelArtName } from "../utils/pixelArt";
import { needsConfirmation, searchSystemCommands } from "../services/systemCommands";
import { recordLaunch, usageScores } from "../services/usage";

const appWindow = getCurrentWindow();

// Clears the query and closes the panel; assigned once the search view is on screen.
export let resetSearchUI: () => void = () => {};

// Biến lưu trữ (State) của màn hình Search
let allApps: AppInfo[] = []; // Chứa toàn bộ app lấy từ hệ thống
let filteredApps: AppInfo[] = []; // Chứa app đang hiển thị
let selectedIndex = 0; // Vị trí đang highlight
let appSearchIndex: Fuse<AppInfo> | null = null;
let searchRequestId = 0;
let scanning = false; // nothing found yet, but the file or folder scan is still running
const iconFetchAttempted = new Set<string>();
const filePreviewCache = new Map<string, FilePreview>();
const filePreviewPending = new Set<string>();
let activeFilePreviewPath: string | null = null;
// The item on the caller screen and when it began to ring.
let ringingItem = "";
let ringingStart = 0;

const MAX_VISIBLE_RESULTS = 40;
const SCAN_RETRY_MS = 500;
const MAX_ICON_CACHE_SIZE = 500;
const MAX_FILE_PREVIEW_CACHE_SIZE = 100;

type SearchMode = "apps" | "clipboard" | "folders" | "files" | "calc" | "system";

// The id of a system command waiting for its confirming Enter; its row and preview say so. Any other
// key, typing, a click on another row or a reset clears it; it also expires after CONFIRM_WINDOW_MS.
let armedCommand: string | null = null;
let armedTimer: ReturnType<typeof setTimeout> | undefined;
const CONFIRM_WINDOW_MS = 3000;

// Enter was pressed before the results of the typed text came: it opens the first of them. The same
// actions that clear an armed command cancel it.
let enterPending = false;

// The items whose launch, copy or command has not ended yet. Per item, because a launch from an
// unreachable network drive can take long and must not block the others.
const opening = new Set<string>();

function arm(id: string) {
  armedCommand = id;
  armedTimer = setTimeout(disarm, CONFIRM_WINDOW_MS);
  renderSearchResultsAndPreview();
}

function disarm() {
  enterPending = false;
  if (!armedCommand) return;
  clearTimeout(armedTimer);
  armedCommand = null;
  renderSearchResultsAndPreview();
}

function detectMode(query: string): SearchMode {
  const q = query.trim();
  if (q.startsWith(CLIPBOARD_SEARCH_PREFIX)) return "clipboard";
  if (q.startsWith(FOLDER_SEARCH_PREFIX)) return "folders";
  if (q.startsWith(FILE_SEARCH_PREFIX)) return "files";
  if (q.startsWith(SYSTEM_SEARCH_PREFIX)) return "system";
  if (q.startsWith(CALC_PREFIX)) return "calc";
  return "apps";
}

const MODE_KEYS: Record<SearchMode, { placeholder: Parameters<typeof t>[0]; tips: Parameters<typeof t>[0]; badge: Parameters<typeof t>[0]; icon: PixelArtName }> = {
  apps:      { placeholder: "search.placeholder.apps",      tips: "search.tips.apps",      badge: "search.mode.apps", icon: "app" },
  clipboard: { placeholder: "search.placeholder.clipboard", tips: "search.tips.clipboard", badge: "search.mode.clipboard", icon: "clipboard" },
  folders:   { placeholder: "search.placeholder.folders",   tips: "search.tips.folders",   badge: "search.mode.folders", icon: "folder" },
  files:     { placeholder: "search.placeholder.files",     tips: "search.tips.files",     badge: "search.mode.files", icon: "file" },
  calc:      { placeholder: "search.placeholder.calc",      tips: "search.tips.calc",      badge: "search.mode.calc", icon: "calc" },
  system:    { placeholder: "search.placeholder.system",    tips: "search.tips.system",    badge: "search.mode.system", icon: "system" },
};

function updateSearchModeUI(query: string) {
  const mode = detectMode(query);
  const lang = getCurrentLanguage();
  const keys = MODE_KEYS[mode];

  const icon  = document.getElementById("mode-icon") as HTMLImageElement | null;
  const name  = document.getElementById("mode-name");
  const tips  = document.getElementById("footer-tips");
  const input = document.getElementById("search-bar") as HTMLInputElement | null;

  if (icon)  icon.src          = PIXEL_ART[keys.icon];
  if (name)  name.textContent  = t(keys.badge, lang);
  if (tips)  tips.innerHTML    = renderTips(t(keys.tips, lang));
  if (input) input.placeholder = t(keys.placeholder, lang);
}

// Call before a slow action and the result after it: closes the launcher, unless the query or the
// view has changed in the meantime.
function hideIfUnchanged(): () => Promise<void> {
  const input = document.getElementById("search-bar") as HTMLInputElement;
  const query = input.value;
  return async () => {
    if (!input.isConnected || input.value !== query) return;
    resetSearchUI();
    await appWindow.hide();
  };
}

async function copyCalcResult(item: AppInfo): Promise<void> {
  const hide = hideIfUnchanged();
  try {
    await navigator.clipboard.writeText(item.name);
  } catch (error) {
    console.error("Could not copy the result:", error);
    showToast(t("search.copyFailed", getCurrentLanguage()), "error");
    return;
  }
  await hide();
}

// Copies the original entry held by the backend; the preview here may be truncated or a thumbnail.
async function copyClipboardEntry(item: AppInfo): Promise<void> {
  if (!item.entryId) return;
  const hide = hideIfUnchanged();
  if (await copyClipboardItem(item.entryId)) {
    await hide();
  } else {
    showToast(t("search.copyFailed", getCurrentLanguage()), "error");
  }
}

function formatResultSize(sizeBytes?: number): string {
  if (sizeBytes == null || Number.isNaN(sizeBytes)) {
    return t("search.unknownSize", getCurrentLanguage());
  }

  const units = [t("search.bytes", getCurrentLanguage()), "KB", "MB", "GB", "TB"];
  let value = sizeBytes;
  let unitIndex = 0;

  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }

  if (unitIndex === 0) {
    return `${Math.round(value)} ${units[0]}`;
  }

  const rounded = Math.round(value * 10) / 10;
  const display = Number.isInteger(rounded) ? `${rounded}` : rounded.toFixed(1);
  return `${display} ${units[unitIndex]}`;
}

function formatCharCount(charCount?: number): string {
  const safe = Math.max(0, charCount ?? 0);
  return `${safe.toLocaleString()} ${t("search.chars", getCurrentLanguage())}`;
}

function buildSearchIndex(apps: AppInfo[]) {
  appSearchIndex = new Fuse(apps, {
    keys: [
      { name: "name", weight: 0.8 },
      { name: "path", weight: 0.2 },
    ],
    includeScore: true,
    shouldSort: true,
    threshold: 0.35,
    ignoreLocation: true,
    findAllMatches: false,
  });
}

// Most used first; apps with equal usage keep their order (Array.prototype.sort is stable).
function byUsage(apps: AppInfo[], scores: Map<string, number>): AppInfo[] {
  return [...apps].sort(
    (a, b) => (scores.get(b.path) ?? 0) - (scores.get(a.path) ?? 0),
  );
}

function searchApps(query: string): AppInfo[] {
  const q = query.trim();
  const scores = usageScores();
  // Nothing typed, nothing listed: the panel is closed, so nothing hidden may be launched.
  if (!q) return [];

  // Với query rất ngắn, ưu tiên contains để cảm giác tức thì hơn
  if (q.length < 2) {
    const lower = q.toLowerCase();
    const matches = allApps.filter((app) =>
      app.name.toLowerCase().includes(lower),
    );
    return byUsage(matches, scores).slice(0, MAX_VISIBLE_RESULTS);
  }

  if (!appSearchIndex) {
    return [];
  }

  // Fuse scores run from 0 (exact) to the 0.35 threshold. Usage lifts a match by at most 0.15:
  // enough for a much-used app to beat a similar match, not a far better one.
  const boost = (app: AppInfo) =>
    Math.min(0.15, 0.05 * Math.log10(1 + (scores.get(app.path) ?? 0)));
  return appSearchIndex
    .search(q, { limit: MAX_VISIBLE_RESULTS })
    .map((r) => ({ app: r.item, rank: (r.score ?? 0) - boost(r.item) }))
    .sort((a, b) => a.rank - b.rank)
    .map((r) => r.app);
}

async function searchWithPrefix(query: string): Promise<SearchResults> {
  // Some keyboards type accents as separate characters; app and command names are composed.
  const q = query.trim().normalize("NFC");

  if (q.startsWith(CLIPBOARD_SEARCH_PREFIX)) {
    const clipboardQuery = q.slice(CLIPBOARD_SEARCH_PREFIX.length).trim();
    return { items: await searchClipboardFromSystem(clipboardQuery), scanning: false };
  }

  if (q.startsWith(FOLDER_SEARCH_PREFIX)) {
    const folderQuery = q.slice(FOLDER_SEARCH_PREFIX.length).trim();
    return searchFoldersFromSystem(folderQuery);
  }

  if (q.startsWith(FILE_SEARCH_PREFIX)) {
    const fileQuery = q.slice(FILE_SEARCH_PREFIX.length).trim();
    return searchFilesFromSystem(fileQuery);
  }

  if (q.startsWith(SYSTEM_SEARCH_PREFIX)) {
    const commandQuery = q.slice(SYSTEM_SEARCH_PREFIX.length);
    return { items: searchSystemCommands(commandQuery, getCurrentLanguage()), scanning: false };
  }

  if (q.startsWith(CALC_PREFIX)) {
    const value = evaluate(q.slice(CALC_PREFIX.length));
    const items = value === null ? [] : [{ name: formatResult(value), path: "", kind: "Calc" }];
    return { items, scanning: false };
  }

  return { items: searchApps(q), scanning: false };
}

function scrollActiveResultIntoView() {
  const list = document.getElementById("results-list");
  const active = list?.querySelector(
    ".result-item.active",
  ) as HTMLElement | null;
  active?.scrollIntoView({ block: "nearest" });
}

function renderSearchResultsAndPreview() {
  // Only the search bar is shown until something is typed.
  const input = document.getElementById("search-bar") as HTMLInputElement | null;
  // No search bar means Settings is on screen, and its root is also #app: leave it alone.
  if (!input) return;
  const query = input.value.trim();
  // The next search asks again: files may have changed, and a preview that failed may work by then.
  if (!query) filePreviewCache.clear();
  // An unfinished sum or prefix has no results yet: the phone would flash while typing.
  const unfinished = query === "@" || detectMode(query) === "calc";
  const noResults = !!query && filteredApps.length === 0 && !unfinished;
  const app = document.getElementById("app");
  app?.classList.toggle("collapsed", !query);
  app?.classList.toggle("no-results", noResults);
  const active = renderResultsList(
    "results-list",
    filteredApps,
    selectedIndex,
    noResults && !scanning,
    scanning,
    armedCommand,
  );
  renderPreviewPane(active);
  scrollActiveResultIntoView();
  void hydrateVisibleAppIcons();
  void hydrateVisibleFilePreviews();
}

async function hydrateVisibleAppIcons() {
  const targets = filteredApps
    .filter((app) => app.kind === "App" && !app.icon && !!app.path)
    .filter((app) => !iconFetchAttempted.has(app.path))
    .slice(0, 10);

  if (targets.length === 0) return;

  // H5: evict cache to bound memory in long sessions
  if (iconFetchAttempted.size >= MAX_ICON_CACHE_SIZE) {
    iconFetchAttempted.clear();
  }
  targets.forEach((app) => iconFetchAttempted.add(app.path));

  const loaded = await Promise.all(
    targets.map(async (app) => ({
      path: app.path,
      icon: await getAppIconFromSystem(app.path),
    })),
  );

  for (const item of loaded) {
    if (!item.icon) continue;

    for (const app of allApps) {
      if (app.path === item.path && !app.icon) {
        app.icon = item.icon; // results are the same objects
      }
    }
  }

  showLoadedIcons();
  void hydrateVisibleAppIcons(); // next batch, if any
}

// Swaps the pictures in place: a redraw would lose the scroll position and a click in progress.
function showLoadedIcons() {
  document.querySelectorAll<HTMLImageElement>(".result-icon").forEach((img, index) => {
    const icon = filteredApps[index]?.icon;
    if (icon && img.getAttribute("src") !== icon) img.src = icon;
  });

  const icon = filteredApps[selectedIndex]?.icon;
  const previewIcon = document.querySelector<HTMLImageElement>(".preview-icon.art");
  if (icon && previewIcon) {
    previewIcon.src = icon;
    previewIcon.classList.remove("art");
  }
}

async function hydrateFilePreview(path: string) {
  if (filePreviewCache.has(path) || filePreviewPending.has(path)) return;

  filePreviewPending.add(path);
  const preview = await getFilePreviewFromSystem(path);
  filePreviewPending.delete(path);

  // H5: evict cache to bound memory in long sessions
  if (filePreviewCache.size >= MAX_FILE_PREVIEW_CACHE_SIZE) {
    filePreviewCache.clear();
  }
  // Remember a failure too, or the redraw below would ask again, forever.
  filePreviewCache.set(path, preview ?? { kind: "none" });

  if (activeFilePreviewPath === path) {
    renderPreviewPane(filteredApps[selectedIndex] ?? null);
  }
}

async function hydrateVisibleFilePreviews() {
  const targets = filteredApps
    .filter((app) => app.kind === "File" && !!app.path)
    .filter((app) => !filePreviewCache.has(app.path))
    .filter((app) => !filePreviewPending.has(app.path))
    .slice(0, 3);

  if (targets.length === 0) return;

  await Promise.all(targets.map((app) => hydrateFilePreview(app.path)));
}

function buildFilePreviewMarkup(preview: FilePreview | null): string {
  if (!preview) {
    return `<div class="preview-box preview-muted">${t(
      "search.previewLoading",
      getCurrentLanguage(),
    )}</div>`;
  }

  if (preview.kind === "image" && preview.dataUrl) {
    return `<div class="preview-box"><img src="${preview.dataUrl}" class="preview-image" alt="" /></div>`;
  }

  if (preview.kind === "text" && preview.text != null) {
    const truncated = preview.truncated
      ? `<div class="preview-note">${t("search.previewTruncated", getCurrentLanguage())}</div>`
      : "";
    return `<div class="preview-box"><div class="preview-text">${escapeHtml(
      preview.text,
    )}</div>${truncated}</div>`;
  }

  return `<div class="preview-box preview-muted">${t(
    preview.kind === "too-large" ? "search.imageTooLarge" : "search.previewUnavailable",
    getCurrentLanguage(),
  )}</div>`;
}

function buildCallerMarkup(app: AppInfo): string {
  const item = [app.kind, app.path, app.name].join("|");
  if (item !== ringingItem) {
    ringingItem = item;
    ringingStart = performance.now();
  }
  // The pane is rebuilt when a file preview loads: carry on from there instead of ringing again.
  const since = Math.round(ringingStart - performance.now());
  const isFile = app.kind === "File";
  const cloud = `<img src="${PIXEL_ART.cloud}" class="cloud" alt="" />`;
  const rings = `<img src="${PIXEL_ART.ringSmall}" class="ring" alt="" /><img src="${PIXEL_ART.ringLarge}" class="ring large" alt="" />`;
  return `
    <div class="caller${isFile ? " small" : ""}" style="--since:${since}ms">
      ${isFile ? "" : cloud + cloud}
      <span class="rings left">${rings}</span>
      <img src="${iconFor(app)}" class="preview-icon${app.icon ? "" : " art"}" alt="" />
      <span class="rings">${rings}</span>
    </div>`;
}

function buildCallMarkup(app: AppInfo): string {
  const size = app.kind === "Calc" || app.kind === "System" ? "" : formatResultSize(app.sizeBytes);

  const isArmed = !!armedCommand && app.entryId === armedCommand;

  let filePreview = "";
  if (app.kind === "File") {
    const previewData = filePreviewCache.get(app.path) ?? null;
    if (!previewData) {
      void hydrateFilePreview(app.path);
    }
    filePreview = buildFilePreviewMarkup(previewData);
  }

  return `
    ${buildCallerMarkup(app)}
    <div class="preview-info">
      <div>
        <div class="preview-title">${escapeHtml(app.name)}</div>
        <div class="preview-meta">
          ${isArmed ? `<span class="armed">${t("system.confirmAgain", getCurrentLanguage())}</span>` : `<span>${escapeHtml(kindLabel(app))}</span>`}
          ${size ? `<span>${size}</span>` : ""}
        </div>
      </div>
      ${filePreview}
      ${app.path ? `<div class="preview-path">${escapeHtml(app.path)}</div>` : ""}
    </div>
  `;
}

function buildMessageMarkup(app: AppInfo): string {
  const isImage = app.clipboardType === "image" && !!app.clipboardImageDataUrl;
  const content = isImage
    ? `<img src="${app.clipboardImageDataUrl}" class="preview-image" alt="${escapeHtml(clipboardTitle(app))}" />`
    : `<div class="preview-text">${escapeHtml(app.clipboardText || "")}</div>`;
  const deleteLabel = t("search.deleteClipboard", getCurrentLanguage());

  return `
    <div class="message"><div class="bubble">${content}</div></div>
    <div class="preview-info">
      <div class="preview-meta">
        <span>${app.clipboardType === "image" ? "" : formatCharCount(app.charCount)}</span>
        <button id="clipboard-delete-btn" class="clipboard-delete-btn" type="button" title="${deleteLabel} (Ctrl+D)">${deleteLabel}</button>
      </div>
    </div>
  `;
}

function renderPreviewPane(app: AppInfo | null) {
  const preview = document.getElementById("preview-pane");
  if (!preview) return;

  // Collapsed, the pane is out of sight: the next search has to ring again.
  if (!app || document.getElementById("app")?.classList.contains("collapsed")) {
    activeFilePreviewPath = null;
    ringingItem = "";
    preview.innerHTML = "";
    return;
  }

  activeFilePreviewPath = app.kind === "File" ? app.path : null;
  preview.innerHTML = app.kind === "Clipboard" ? buildMessageMarkup(app) : buildCallMarkup(app);

  if (app.kind === "Clipboard" && app.entryId) {
    const deleteButton = document.getElementById("clipboard-delete-btn");
    deleteButton?.addEventListener("click", async () => {
      const ok = await deleteClipboardItemFromSystem(app.entryId!);
      if (!ok) return;

      filteredApps = filteredApps.filter((x) => x.entryId !== app.entryId);
      if (selectedIndex >= filteredApps.length) {
        selectedIndex = Math.max(0, filteredApps.length - 1);
      }
      renderSearchResultsAndPreview();
      document.getElementById("search-bar")?.focus(); // the button is gone
    });
  }
}

export function getSearchView(): string {
  const lang = getCurrentLanguage();

  return `
    <div id="app" class="collapsed">
      <div class="search-container">
        <div class="search-input-wrapper">
          <input type="text" id="search-bar" aria-label="${t("search.placeholder.apps", lang)}" placeholder="${t("search.placeholder.apps", lang)}" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false" data-lpignore="true" autofocus />
        </div>
        <span id="mode-badge" class="mode-badge"><img id="mode-icon" src="${PIXEL_ART.app}" alt="" /><span id="mode-name">${t("search.mode.apps", lang)}</span></span>
      </div>
      <div class="content-container">
        <div id="results-list" class="results-list" role="listbox" aria-labelledby="search-bar">
          <div class="results-empty">${t("search.loading", lang)}</div>
        </div>
        <div id="preview-pane" class="preview-pane" aria-live="polite"></div>
      </div>
      <div class="footer">
        <div id="footer-tips" class="footer-tips">${renderTips(t("search.tips.apps", lang))}</div>
        <div class="footer-credit">made by mercury</div>
      </div>
    </div>
  `;
}

// Hàm này CHỈ được gọi SAU KHI HTML ở trên đã nằm trong màn hình
export async function initSearchLogic(_navigate: (path: any) => void) {
  // Lúc này getElementById chắc chắn sẽ tìm thấy
  const searchInput = document.getElementById("search-bar") as HTMLInputElement;
  searchInput.setAttribute("autocomplete", "off");
  searchInput.setAttribute("autocorrect", "off");
  searchInput.setAttribute("autocapitalize", "off");
  searchInput.setAttribute("spellcheck", "false");
  searchInput.setAttribute("name", "focux-search");
  // `autofocus` does not fire again when the view is re-rendered, e.g. back from Settings.
  searchInput.focus();

  // The text the list on screen belongs to. Typing changes the box first and the list later.
  let shownQuery = "";
  // Until the results of the typed text are here, no key or click may act on the old list.
  const isShown = () => searchInput.value.trim() === shownQuery;
  enterPending = false;

  resetSearchUI = () => {
    disarm();
    shownQuery = "";
    searchInput.value = ""; // Xóa chữ trên thanh search
    filteredApps = [];
    selectedIndex = 0; // Đưa highlight về mục trên cùng
    updateSearchModeUI("");
    renderSearchResultsAndPreview();
  };

  const isCurrent = (requestId: number, query: string) =>
    searchInput.isConnected &&
    requestId === searchRequestId &&
    searchInput.value.trim() === query;

  const showResults = (query: string, results: SearchResults) => {
    const openFirst = enterPending;
    enterPending = false;
    shownQuery = query;
    filteredApps = results.items;
    selectedIndex = 0;
    scanning = results.scanning && results.items.length === 0;
    // The new list may no longer have the armed command selected.
    if (filteredApps[0]?.entryId !== armedCommand) disarm();
    renderSearchResultsAndPreview();
    if (openFirst) void openSelected();
    if (!scanning) return;
    const requestId = searchRequestId;
    setTimeout(() => {
      if (isCurrent(requestId, query)) void runSearch(query);
    }, SCAN_RETRY_MS);
  };

  const runSearch = async (query: string) => {
    const requestId = ++searchRequestId;
    const results = await searchWithPrefix(query);
    // Drop results for text no longer in the box, e.g. cleared by a reset while searching.
    // The same goes for a view that has been replaced since.
    if (isCurrent(requestId, query)) showResults(query, results);
  };

  // 1. Tải dữ liệu ngầm từ Rust ngay khi màn hình khởi tạo
  allApps = await fetchAppsFromSystem();
  iconFetchAttempted.clear(); // the new list has none of the icons loaded before
  buildSearchIndex(allApps);
  // Text may have been typed while the apps were loading.
  const initialQuery = searchInput.value.trim();
  const initial = await searchWithPrefix(initialQuery);
  // A newer view replaced this one while loading: it owns the shared state now.
  if (!searchInput.isConnected) return;
  // Nothing listens for typing yet, so search again for text that changed in the meantime.
  const typed = searchInput.value.trim();
  if (typed === initialQuery) showResults(initialQuery, initial);
  else void runSearch(typed);

  const openSelected = async () => {
    const item = filteredApps[selectedIndex];
    if (!item) return;
    const key = item.entryId || item.path || item.name;
    if (opening.has(key)) return;
    opening.add(key);
    try {
      await openItem(item);
    } finally {
      opening.delete(key);
    }
  };

  const openItem = async (selectedApp: AppInfo) => {
    if (selectedApp.kind === "Clipboard") {
      await copyClipboardEntry(selectedApp);
      return;
    }
    if (selectedApp.kind === "Calc") {
      await copyCalcResult(selectedApp);
      return;
    }
    if (selectedApp.kind === "System" && selectedApp.entryId) {
      await runSystemEntry(selectedApp.entryId);
      return;
    }

    const hide = hideIfUnchanged();
    try {
      await launchApp(selectedApp.path);
    } catch (error) {
      console.error("Launch failed:", error);
      showToast(t("search.launchFailed", getCurrentLanguage()), "error");
      return;
    }
    if (selectedApp.kind === "App") recordLaunch(selectedApp.path);
    await hide();
  };

  const runSystemEntry = async (id: string) => {
    const lang = getCurrentLanguage();
    const confirm = needsConfirmation(id);
    if (confirm && armedCommand !== id) {
      arm(id);
      return;
    }
    disarm();
    const hide = hideIfUnchanged();

    // Lock and Sleep (the commands without confirmation) take the screen away, and Sleep only
    // returns after the PC wakes up: hide first. The others hide once they have started.
    if (!confirm) {
      resetSearchUI();
      await appWindow.hide();
    }
    try {
      await runSystemCommand(id);
    } catch (error) {
      console.error("System command failed:", error);
      showToast(t("system.failed", lang), "error");
      return;
    }
    if (confirm) await hide();
  };

  // Mouse: click selects, double-click opens. Focus stays in the search bar.
  const resultsList = document.getElementById("results-list");
  const indexFromEvent = (e: MouseEvent): number | null => {
    const item = (e.target as HTMLElement).closest<HTMLElement>(".result-item");
    return item ? Number(item.dataset.index) : null;
  };
  resultsList?.addEventListener("mousedown", (e) => e.preventDefault());
  resultsList?.addEventListener("click", (e) => {
    const index = indexFromEvent(e);
    if (index == null) return;
    if (!isShown()) {
      enterPending = false;
      return;
    }
    if (index === selectedIndex) return;
    disarm(); // a different item: the armed command no longer applies
    selectedIndex = index;
    renderSearchResultsAndPreview();
  });
  resultsList?.addEventListener("dblclick", (e) => {
    if (indexFromEvent(e) != null && isShown()) void openSelected();
  });

  // 2. Xử lý gõ phím tìm kiếm
  // H7: removed redundant requestAnimationFrame wrapper; debounce already batches input
  const handleSearch = debounce(runSearch, 35);

  setupSearchBar(searchInput, handleSearch);

  searchInput.addEventListener("input", () => {
    disarm();
    updateSearchModeUI(searchInput.value);
    // Closing does not wait for the debounce.
    if (!searchInput.value.trim()) {
      shownQuery = "";
      filteredApps = [];
      selectedIndex = 0;
      renderSearchResultsAndPreview();
    }
  });
  updateSearchModeUI(searchInput.value);

  // LẮNG NGHE ĐIỀU HƯỚNG BÀN PHÍM
  searchInput.addEventListener("keydown", async (e) => {
    const selected = isShown() ? filteredApps[selectedIndex] : undefined;
    if (e.key !== "Enter") disarm();
    // Tab only moves the selection; without results it must not take the focus away.
    if (e.key === "Tab") e.preventDefault();

    if (
      e.ctrlKey &&
      e.key.toLowerCase() === "c" &&
      selected?.kind === "Clipboard"
    ) {
      e.preventDefault();
      await openSelected();
      return;
    }

    if (
      e.ctrlKey &&
      e.key.toLowerCase() === "d" &&
      selected?.kind === "Clipboard"
    ) {
      e.preventDefault();
      if (!selected.entryId) return;

      const ok = await deleteClipboardItemFromSystem(selected.entryId);
      if (!ok) return;

      filteredApps = filteredApps.filter((x) => x.entryId !== selected.entryId);
      if (selectedIndex >= filteredApps.length) {
        selectedIndex = Math.max(0, filteredApps.length - 1);
      }
      renderSearchResultsAndPreview();
      return;
    }

    if (e.key === "Escape") {
      resetSearchUI();
      await appWindow.hide();
      return;
    }

    if (!isShown() && ["Enter", "Tab", "ArrowDown", "ArrowUp"].includes(e.key)) {
      e.preventDefault();
      if (e.key === "Enter" && !e.repeat) enterPending = true;
      return;
    }

    const total = filteredApps.length;
    if (total === 0) return;

    if (e.key === "ArrowDown" || (e.key === "Tab" && !e.shiftKey)) {
      e.preventDefault();
      // Logic vòng tròn: (0 -> 1 -> 2 -> 0)
      selectedIndex = (selectedIndex + 1) % total;
      renderSearchResultsAndPreview();
    } else if (e.key === "ArrowUp" || (e.key === "Tab" && e.shiftKey)) {
      e.preventDefault();
      // Logic vòng tròn ngược: (0 -> 2 -> 1 -> 0)
      selectedIndex = (selectedIndex - 1 + total) % total;
      renderSearchResultsAndPreview();
    } else if (e.key === "Enter") {
      e.preventDefault();
      // A held Enter repeats: it must never confirm a system command or open an item again.
      if (e.repeat) return;
      await openSelected();
    }
  });

}
