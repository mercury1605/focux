// src/utils/constants.ts

export const WINDOW_RESIZABLE = false;

export const FOLDER_SEARCH_PREFIX = "@d";
export const CLIPBOARD_SEARCH_PREFIX = "@c";
export const FILE_SEARCH_PREFIX = "@f";
export const CALC_PREFIX = "=";
export const SYSTEM_SEARCH_PREFIX = "@s";

// Lightweight 2D folder icon (SVG data URI) for high performance rendering.
export const FOLDER_ICON_DATA_URI =
  "data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'><path fill='%23F4B73F' d='M6 18a6 6 0 0 1 6-6h14l5 6h21a6 6 0 0 1 6 6v4H6v-10z'/><rect x='6' y='24' width='52' height='30' rx='6' fill='%23F2C14E'/><rect x='10' y='28' width='44' height='22' rx='4' fill='%23FFD978'/></svg>";

export const CLIPBOARD_ICON_DATA_URI =
  "data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'><rect x='14' y='10' width='36' height='48' rx='6' fill='%2381C8F6'/><rect x='22' y='6' width='20' height='10' rx='4' fill='%23B8E5FF'/><rect x='20' y='22' width='24' height='4' rx='2' fill='%23EAF9FF'/><rect x='20' y='30' width='20' height='4' rx='2' fill='%23EAF9FF'/><rect x='20' y='38' width='16' height='4' rx='2' fill='%23EAF9FF'/></svg>";

// Fallback for apps whose icon has not loaded (or has none): neutral 2x2 app grid.
export const APP_ICON_DATA_URI =
  "data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'><rect x='6' y='6' width='52' height='52' rx='14' fill='%234a5b94' fill-opacity='0.08' stroke='%234a5b94' stroke-opacity='0.28' stroke-width='2'/><g fill='%234a5b94' fill-opacity='0.55'><rect x='18' y='18' width='12' height='12' rx='3'/><rect x='34' y='18' width='12' height='12' rx='3'/><rect x='18' y='34' width='12' height='12' rx='3'/><rect x='34' y='34' width='12' height='12' rx='3' fill-opacity='0.3'/></g></svg>";

// Chiều cao thanh search
export const SEARCH_BAR_HEIGHT = 56;

export const RESULTS_WIDTH_PERCENT = 40;
export const PREVIEW_WIDTH_PERCENT = 60;
