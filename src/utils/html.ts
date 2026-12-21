// Escape untrusted text (app names, paths, clipboard content) before it goes into innerHTML.
export function escapeHtml(input: string): string {
  return input
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

export function showToast(message: string, kind: "success" | "error" = "success") {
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
  }, 1600);
}
