import { PIXEL_ART } from "./pixelArt";

// Escape untrusted text (app names, paths, clipboard content) before it goes into innerHTML.
export function escapeHtml(input: string): string {
  return input
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

/** Footer hints as HTML: "[Enter] open  [@c] clipboard" has keys in brackets and two spaces between hints. */
export function renderTips(tips: string): string {
  return escapeHtml(tips)
    .split(/ {2,}/)
    .map((tip) => `<span>${tip.replace(/\[([^\]]+)\]/g, (_, key) => `<kbd>${keycap(key)}</kbd>`)}</span>`)
    .join("");
}

// The pixel font has no arrows.
function keycap(key: string): string {
  return key
    .replace("↑", `<img src="${PIXEL_ART.up}" alt="↑" />`)
    .replace("↓", `<img src="${PIXEL_ART.down}" alt="↓" />`);
}

export function showToast(
  message: string,
  kind: "success" | "error" = "success",
  duration = 1600,
) {
  document.getElementById("app-toast")?.remove();

  const toast = document.createElement("div");
  toast.id = "app-toast";
  toast.className = kind === "error" ? "app-toast error" : "app-toast";
  toast.setAttribute("role", "status");
  const icon = kind === "error" ? "M4 4l8 8M12 4l-8 8" : "M3 8.5l3 3 7-7";
  toast.innerHTML = `<span class="app-toast-icon" aria-hidden="true"><svg viewBox="0 0 16 16" width="10" height="10"><path d="${icon}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg></span><span></span>`;
  toast.lastElementChild!.textContent = message;

  document.body.appendChild(toast);
  requestAnimationFrame(() => toast.classList.add("show"));

  setTimeout(() => {
    toast.classList.remove("show");
    setTimeout(() => toast.remove(), 220);
  }, duration);
}
