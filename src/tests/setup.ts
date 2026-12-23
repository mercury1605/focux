import { vi } from "vitest";
import type { AppInfo } from "../services/commands";

// Only the Tauri boundary is mocked; everything above it is the real code.
export const invoke = vi.fn();
export const hide = vi.fn(async () => {});
export const setSize = vi.fn(async () => {});
export const onFocusChanged = vi.fn();
export const isFocused = vi.fn(async () => false);
export const isVisible = vi.fn(async () => true);
export const isMinimized = vi.fn(async () => false);
export const listen = vi.fn(async (_event: string, _handler: () => void) => () => {});

export function clip(id: string, text: string): AppInfo {
  return {
    name: text,
    path: "",
    kind: "Clipboard",
    entryId: id,
    clipboardType: "text",
    clipboardText: text,
  };
}

export function mockBackend(handlers: Record<string, unknown>) {
  invoke.mockReset();
  hide.mockClear();
  invoke.mockImplementation(async (cmd: string) => {
    const value = handlers[cmd] ?? null;
    if (value instanceof Error) throw value;
    return value;
  });
}

vi.mock("@tauri-apps/api/core", () => ({ invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen }));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    hide,
    show: vi.fn(),
    setResizable: vi.fn(),
    setSize,
    onFocusChanged,
    isFocused,
    isVisible,
    isMinimized,
  }),
}));

// jsdom does not implement scrollIntoView.
Element.prototype.scrollIntoView = () => {};
