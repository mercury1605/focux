// src/components/resultsList.ts
import { AppInfo } from "../services/commands";
import { escapeHtml } from "../utils/html";
import { PIXEL_ART, PixelArtName } from "../utils/pixelArt";
import { getCurrentLanguage, MessageKey, t } from "../services/i18n";

function formatDisplayPath(fullPath: string): string {
  const normalized = fullPath.replace(/\\/g, "/").replace(/\/+/g, "/");
  const parts = normalized.split("/").filter(Boolean);

  // Parent path only (exclude current folder name)
  const parentParts = parts.slice(0, -1);

  if (parentParts.length === 0) {
    return normalized;
  }

  // Keep full parent path for shallow hierarchy (<= 3 parent levels)
  if (parentParts.length <= 3) {
    // Restore leading slash for absolute Unix-like paths
    if (normalized.startsWith("/")) {
      return `/${parentParts.join("/")}`;
    }
    return parentParts.join("/");
  }

  // Deep parent path: show only last 3 parent levels with ellipsis
  return `.../${parentParts.slice(-3).join("/")}`;
}

const KIND_ART: Record<string, PixelArtName> = {
  Folder: "folder",
  File: "file",
  Clipboard: "clipboard",
  System: "system",
  Calc: "calc",
};

export function iconFor(app: AppInfo): string {
  return app.icon || PIXEL_ART[KIND_ART[app.kind] ?? "app"];
}

// `kind` is an identifier shared with the backend; this is its name on screen.
export function kindLabel(app: AppInfo): string {
  return t(`kind.${app.kind}` as MessageKey, getCurrentLanguage());
}

// The backend names an image, or text with a blank first line, in English.
export function clipboardTitle(app: AppInfo): string {
  if (app.clipboardType === "image") return t("clipboard.image", getCurrentLanguage());
  const blank = !app.clipboardText?.split("\n", 1)[0].trim();
  return blank ? t("clipboard.text", getCurrentLanguage()) : app.name;
}

export function renderResultsList(
  containerId: string,
  apps: AppInfo[],
  selectedIndex: number = 0,
  mascot = false,
  scanning = false,
  armedId: string | null = null,
): AppInfo | null {
  const container = document.getElementById(containerId);
  if (!container) return null;

  if (apps.length === 0) {
    const phone = mascot ? `<img src="${PIXEL_ART.phone}" class="mascot" alt="" />` : "";
    container.innerHTML = `<div class="results-empty">${phone}${t(scanning ? "search.scanning" : "search.noResults", getCurrentLanguage())}</div>`;
    return null;
  }

  const html = apps
    .map((app, index) => {
      const isActive = index === selectedIndex;
      // A command waiting for its second Enter says so in place of its kind.
      const isArmed = !!armedId && app.entryId === armedId;
      const kind = isArmed ? t("system.confirmAgain", getCurrentLanguage()) : escapeHtml(kindLabel(app));
      const isClipboard = app.kind === "Clipboard";

      const metaMarkup =
        app.kind === "Folder"
          ? `<div class="result-meta">
               <span class="result-kind">${kind}</span>
               <span class="result-dot" aria-hidden="true">·</span>
               <span class="result-path">${escapeHtml(formatDisplayPath(app.path))}</span>
             </div>`
          : `<div class="result-kind">${kind}</div>`;

      return `
      <div class="result-item${isActive ? " active" : ""}${isArmed ? " armed" : ""}" role="option" aria-selected="${isActive}" data-index="${index}">
        <img src="${iconFor(app)}" class="result-icon" alt="" />
        <div class="result-text">
          <div class="result-title${isClipboard ? " reading" : ""}">${escapeHtml(isClipboard ? clipboardTitle(app) : app.name)}</div>
          ${metaMarkup}
        </div>
      </div>
    `;
    })
    .join("");

  container.innerHTML = html;
  return apps[selectedIndex] ?? null;
}
