// src/services/commands.ts
import { invoke } from "@tauri-apps/api/core";

// Định nghĩa Type an toàn khớp với Struct bên Rust
export interface AppInfo {
  name: string;
  path: string;
  kind: string;
  icon?: string;
  sizeBytes?: number;
  entryId?: string;
  charCount?: number;
  clipboardText?: string;
  clipboardImageDataUrl?: string;
  clipboardType?: "text" | "image" | string;
}

// Results from a background index. `scanning`: a scan is running, so more may turn up.
export interface SearchResults {
  items: AppInfo[];
  scanning: boolean;
}

export interface FilePreview {
  kind: "image" | "text" | "too-large" | "none" | string;
  dataUrl?: string;
  text?: string;
  truncated?: boolean;
}

export async function fetchAppsFromSystem(): Promise<AppInfo[]> {
  try {
    // Gọi command "fetch_apps" đã đăng ký bên Rust
    return await invoke<AppInfo[]>("fetch_apps");
  } catch (error) {
    console.error("Lỗi lấy danh sách app:", error);
    return [];
  }
}

export async function getAppIconFromSystem(
  path: string,
): Promise<string | null> {
  try {
    return await invoke<string | null>("get_app_icon_cmd", { path });
  } catch (error) {
    console.error("Failed to get app icon:", error);
    return null;
  }
}

export async function searchFoldersFromSystem(
  query: string,
): Promise<SearchResults> {
  try {
    return await invoke<SearchResults>("search_folders_cmd", { query });
  } catch (error) {
    console.error("Failed to search folders:", error);
    return { items: [], scanning: false };
  }
}

export async function searchFilesFromSystem(
  query: string,
): Promise<SearchResults> {
  try {
    return await invoke<SearchResults>("search_files_cmd", { query });
  } catch (error) {
    console.error("Failed to search files:", error);
    return { items: [], scanning: false };
  }
}

export async function getFilePreviewFromSystem(
  path: string,
): Promise<FilePreview | null> {
  try {
    return await invoke<FilePreview>("get_file_preview_cmd", { path });
  } catch (error) {
    console.error("Failed to get file preview:", error);
    return null;
  }
}

export async function setFolderIndexOptions(
  maxDepth: number,
  maxEntries: number,
): Promise<boolean> {
  try {
    return await invoke<boolean>("set_folder_index_options_cmd", {
      maxDepth,
      maxEntries,
    });
  } catch (error) {
    console.error("Failed to update folder index options:", error);
    return false;
  }
}

export async function setLaunchWithWindows(enabled: boolean): Promise<boolean> {
  try {
    return await invoke<boolean>("set_launch_with_windows_cmd", { enabled });
  } catch (error) {
    console.error("Failed to set launch with windows:", error);
    return await getLaunchWithWindows();
  }
}

export async function getLaunchWithWindows(): Promise<boolean> {
  try {
    return await invoke<boolean>("get_launch_with_windows_cmd");
  } catch (error) {
    console.error("Failed to get launch with windows:", error);
    return false;
  }
}

// Rethrow, unlike most wrappers here: config.ts falls back to localStorage or lets the caller report it.
export async function loadConfigJson(): Promise<string | null> {
  return await invoke<string | null>("load_config_json_cmd");
}

export async function saveConfigJson(configJson: string): Promise<void> {
  await invoke<boolean>("save_config_json_cmd", { configJson });
}

// Opens the "Save as" dialog; false when it is cancelled. Rethrows: the view reports a failed export.
export async function exportConfig(configJson: string): Promise<boolean> {
  return await invoke<boolean>("export_config_cmd", { configJson });
}

export async function setTrayLabels(labels: { open: string; update: string; exit: string }): Promise<void> {
  try {
    await invoke("set_tray_labels_cmd", labels);
  } catch (error) {
    console.error("Failed to set the tray labels:", error);
  }
}

// Looks for a newer version and downloads it: the version that is ready, or null. Rethrows: updates.ts reports it.
export async function checkUpdate(): Promise<string | null> {
  return await invoke<string | null>("check_update_cmd");
}

// Ends the app on success. Rethrows: updates.ts reports a failure.
export async function installUpdate(): Promise<void> {
  await invoke("install_update_cmd");
}

// Rethrows, unlike most wrappers here: the view reports a failed system command.
export async function runSystemCommand(id: string): Promise<void> {
  await invoke("run_system_command_cmd", { id });
}

export async function searchClipboardFromSystem(
  query: string,
): Promise<AppInfo[]> {
  try {
    return await invoke<AppInfo[]>("search_clipboard_cmd", { query });
  } catch (error) {
    console.error("Failed to search clipboard:", error);
    return [];
  }
}

export async function deleteClipboardItemFromSystem(
  entryId: string,
): Promise<boolean> {
  try {
    return await invoke<boolean>("delete_clipboard_item_cmd", { entryId });
  } catch (error) {
    console.error("Failed to delete clipboard item:", error);
    return false;
  }
}

export async function copyClipboardItem(entryId: string): Promise<boolean> {
  try {
    return await invoke<boolean>("copy_clipboard_item_cmd", { entryId });
  } catch (error) {
    console.error("Failed to copy clipboard item:", error);
    return false;
  }
}

// Rethrows, like runSystemCommand: the view reports a failed launch.
export async function launchApp(path: string): Promise<void> {
  await invoke("launch_app", { path });
}
