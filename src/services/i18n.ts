import { LanguageCode, loadConfig } from "./config";

export type MessageKey =
  | "settings.title"
  | "settings.tab.advanced"
  | "settings.tab.shortcut"
  | "settings.reset"
  | "settings.resetConfirm"
  | "settings.resetDone"
  | "settings.saveFailed"
  | "settings.exported"
  | "settings.exportFailed"
  | "settings.importFailed"
  | "settings.back"
  | "settings.indexDepth"
  | "settings.indexLimit"
  | "settings.launchWithWindows"
  | "settings.openSettingsShortcut"
  | "settings.language"
  | "settings.configFile"
  | "settings.exportConfig"
  | "settings.importConfig"
  | "settings.lang.en"
  | "settings.lang.vi"
  | "shortcut.toggleLauncher"
  | "shortcut.openSettings"
  | "shortcut.moveSelection"
  | "shortcut.openSelected"
  | "shortcut.deleteClipboard"
  | "shortcut.hideLauncher"
  | "search.placeholder"
  | "search.footerGuide"
  | "search.placeholder.apps"
  | "search.placeholder.clipboard"
  | "search.placeholder.folders"
  | "search.placeholder.files"
  | "search.tips.apps"
  | "search.tips.clipboard"
  | "search.tips.folders"
  | "search.tips.files"
  | "search.mode.apps"
  | "search.mode.clipboard"
  | "search.mode.folders"
  | "search.mode.files"
  | "search.placeholder.calc"
  | "search.tips.calc"
  | "search.mode.calc"
  | "search.copyFailed"
  | "search.launchFailed"
  | "search.placeholder.system"
  | "search.tips.system"
  | "search.mode.system"
  | "system.lock"
  | "system.sleep"
  | "system.restart"
  | "system.shutdown"
  | "system.signout"
  | "system.emptyRecycleBin"
  | "system.confirmAgain"
  | "system.failed"
  | "search.deleteClipboard"
  | "search.noResults"
  | "search.scanning"
  | "search.kind"
  | "search.unknownSize"
  | "search.bytes"
  | "search.chars"
  | "search.previewUnavailable"
  | "search.imageTooLarge"
  | "search.previewLoading"
  | "search.previewTruncated"
  | "search.loading"
  | "clipboard.image"
  | "clipboard.text"
  | "kind.App"
  | "kind.Folder"
  | "kind.File"
  | "kind.Clipboard"
  | "kind.System"
  | "kind.Calc"
  | "tray.open"
  | "tray.exit"
  | "settings.tab.notes"
  | "updates.label"
  | "updates.auto"
  | "updates.manual"
  | "updates.check"
  | "updates.checking"
  | "updates.restart"
  | "updates.ready"
  | "updates.upToDate"
  | "updates.checkFailed"
  | "updates.installFailed";

const messages: Record<LanguageCode, Record<MessageKey, string>> = {
  en: {
    "settings.title": "Settings",
    "settings.tab.advanced": "Advanced",
    "settings.tab.shortcut": "Shortcut",
    "settings.reset": "Reset config to default",
    "settings.resetConfirm": "Press again to reset",
    "settings.resetDone": "Settings reset",
    "settings.saveFailed": "Could not save",
    "settings.exported": "Config exported",
    "settings.exportFailed": "Could not export",
    "settings.importFailed": "Could not import",
    "settings.back": "Back to launcher",
    "settings.indexDepth": "File scan depth",
    "settings.indexLimit": "File scan limit",
    "settings.launchWithWindows": "Launch with Windows",
    "settings.openSettingsShortcut": "Open settings shortcut",
    "settings.language": "Language",
    "settings.configFile": "Config file",
    "settings.exportConfig": "Export config",
    "settings.importConfig": "Import config",
    "settings.lang.en": "English",
    "settings.lang.vi": "Tiếng Việt",
    "shortcut.toggleLauncher": "Show or hide launcher window",
    "shortcut.openSettings": "Open settings screen from launcher",
    "shortcut.moveSelection": "Move selection up/down in result list",
    "shortcut.openSelected": "Open selected app/folder",
    "shortcut.deleteClipboard": "Delete selected clipboard item in @c mode",
    "shortcut.hideLauncher": "Hide launcher window",
    "search.placeholder": "Search...  (@d folders, @f files, @c clipboard)",
    "search.footerGuide": "Tab/Shift+Tab move • Enter open",
    "search.placeholder.apps": "Search apps...",
    "search.placeholder.clipboard": "Search clipboard history...",
    "search.placeholder.folders": "Search folders...",
    "search.placeholder.files": "Search files...  (! for full scan)",
    "search.tips.apps": "[↑↓] navigate  [Enter] open  [@c] clipboard  [@d] folders  [@f] files  [>] system  [=] calculate",
    "search.tips.clipboard": "[↑↓] navigate  [Enter] [Ctrl+C] copy  [Ctrl+D] delete",
    "search.tips.folders": "[↑↓] navigate  [Enter] open folder",
    "search.tips.files": "[↑↓] navigate  [Enter] open  [!] prefix for full drive scan",
    "search.mode.apps": "APP",
    "search.mode.clipboard": "CLIPBOARD",
    "search.mode.folders": "FOLDERS",
    "search.mode.files": "FILES",
    "search.placeholder.calc": "Calculate...  (+ - * / % ^ and parentheses)",
    "search.tips.calc": "[Enter] copy result  [%] remainder  [^] power",
    "search.mode.calc": "CALC",
    "search.copyFailed": "Could not copy",
    "search.launchFailed": "Could not open",
    "search.placeholder.system": "Search system commands...",
    "search.tips.system": "[↑↓] navigate  [Enter] run  Restart, Shut down, Sign out, Empty Recycle Bin need Enter twice",
    "search.mode.system": "SYSTEM",
    "system.lock": "Lock",
    "system.sleep": "Sleep",
    "system.restart": "Restart",
    "system.shutdown": "Shut down",
    "system.signout": "Sign out",
    "system.emptyRecycleBin": "Empty Recycle Bin",
    "system.confirmAgain": "Press Enter again to confirm",
    "system.failed": "Command failed",
    "search.deleteClipboard": "Delete",
    "search.noResults": "No results found",
    "search.scanning": "Still scanning…",
    "search.kind": "Kind",
    "search.unknownSize": "Unknown size",
    "search.bytes": "bytes",
    "search.chars": "chars",
    "search.previewUnavailable": "Preview not available",
    "search.imageTooLarge": "Image too large to preview",
    "search.previewLoading": "Loading preview...",
    "search.previewTruncated": "(preview truncated)",
    "search.loading": "Loading apps…",
    "clipboard.image": "Clipboard Image",
    "clipboard.text": "Clipboard Text",
    "kind.App": "App",
    "kind.Folder": "Folder",
    "kind.File": "File",
    "kind.Clipboard": "Clipboard",
    "kind.System": "System",
    "kind.Calc": "Calc",
    "tray.open": "Open Focux",
    "tray.exit": "Exit",
    "settings.tab.notes": "Release notes",
    "updates.label": "Updates",
    "updates.auto": "Automatic",
    "updates.manual": "Manual",
    "updates.check": "Check for updates",
    "updates.checking": "Checking…",
    "updates.restart": "Restart to update",
    "updates.ready": "Focux {version} is ready. Restart to update.",
    "updates.upToDate": "Focux is up to date",
    "updates.checkFailed": "Could not check for updates",
    "updates.installFailed": "Could not update",
  },
  vi: {
    "settings.title": "Cài đặt",
    "settings.tab.advanced": "Nâng cao",
    "settings.tab.shortcut": "Phím tắt",
    "settings.reset": "Đặt lại mặc định",
    "settings.resetConfirm": "Nhấn lần nữa để đặt lại",
    "settings.resetDone": "Đã đặt lại cài đặt",
    "settings.saveFailed": "Không lưu được",
    "settings.exported": "Đã xuất cấu hình",
    "settings.exportFailed": "Không xuất được",
    "settings.importFailed": "Không nhập được",
    "settings.back": "Quay lại tìm kiếm",
    "settings.indexDepth": "Độ sâu quét thư mục",
    "settings.indexLimit": "Giới hạn số mục quét",
    "settings.launchWithWindows": "Khởi động cùng Windows",
    "settings.openSettingsShortcut": "Phím mở cài đặt",
    "settings.language": "Ngôn ngữ",
    "settings.configFile": "Tệp cấu hình",
    "settings.exportConfig": "Xuất cấu hình",
    "settings.importConfig": "Nhập cấu hình",
    "settings.lang.en": "English",
    "settings.lang.vi": "Tiếng Việt",
    "shortcut.toggleLauncher": "Hiện/ẩn cửa sổ Focux",
    "shortcut.openSettings": "Mở cài đặt từ màn hình tìm kiếm",
    "shortcut.moveSelection": "Di chuyển lựa chọn trong danh sách",
    "shortcut.openSelected": "Mở ứng dụng/thư mục đang chọn",
    "shortcut.deleteClipboard": "Xóa mục clipboard đang chọn ở chế độ @c",
    "shortcut.hideLauncher": "Ẩn Focux",
    "search.placeholder": "Tìm kiếm...  (@d thư mục, @f file, @c clipboard)",
    "search.footerGuide": "Tab/Shift+Tab di chuyển • Enter mở",
    "search.placeholder.apps": "Tìm kiếm ứng dụng...",
    "search.placeholder.clipboard": "Tìm trong lịch sử clipboard...",
    "search.placeholder.folders": "Tìm kiếm thư mục...",
    "search.placeholder.files": "Tìm kiếm tệp...  (! để quét toàn bộ)",
    "search.tips.apps": "[↑↓] chọn  [Enter] mở  [@c] clipboard  [@d] thư mục  [@f] tệp  [>] hệ thống  [=] tính toán",
    "search.tips.clipboard": "[↑↓] chọn  [Enter] [Ctrl+C] sao chép  [Ctrl+D] xóa",
    "search.tips.folders": "[↑↓] chọn  [Enter] mở thư mục",
    "search.tips.files": "[↑↓] chọn  [Enter] mở  [!] để quét toàn bộ ổ đĩa",
    "search.mode.apps": "ỨNG DỤNG",
    "search.mode.clipboard": "CLIPBOARD",
    "search.mode.folders": "THƯ MỤC",
    "search.mode.files": "TỆP",
    "search.placeholder.calc": "Tính toán...  (+ - * / % ^ và dấu ngoặc)",
    "search.tips.calc": "[Enter] sao chép kết quả  [%] chia lấy dư  [^] lũy thừa",
    "search.mode.calc": "TÍNH",
    "search.copyFailed": "Không sao chép được",
    "search.launchFailed": "Không mở được",
    "search.placeholder.system": "Tìm lệnh hệ thống...",
    "search.tips.system": "[↑↓] chọn  [Enter] chạy  Khởi động lại, Tắt máy, Đăng xuất, Dọn thùng rác cần Enter hai lần",
    "search.mode.system": "HỆ THỐNG",
    "system.lock": "Khóa máy",
    "system.sleep": "Ngủ",
    "system.restart": "Khởi động lại",
    "system.shutdown": "Tắt máy",
    "system.signout": "Đăng xuất",
    "system.emptyRecycleBin": "Dọn sạch thùng rác",
    "system.confirmAgain": "Nhấn Enter lần nữa để xác nhận",
    "system.failed": "Không chạy được lệnh",
    "search.deleteClipboard": "Xóa",
    "search.noResults": "Không có kết quả",
    "search.scanning": "Đang quét…",
    "search.kind": "Loại",
    "search.unknownSize": "Không rõ dung lượng",
    "search.bytes": "byte",
    "search.chars": "ký tự",
    "search.previewUnavailable": "Không thể xem trước",
    "search.imageTooLarge": "Ảnh quá lớn để xem trước",
    "search.previewLoading": "Đang tải bản xem trước...",
    "search.previewTruncated": "(đã rút gọn)",
    "search.loading": "Đang tải ứng dụng…",
    "clipboard.image": "Ảnh clipboard",
    "clipboard.text": "Văn bản clipboard",
    "kind.App": "Ứng dụng",
    "kind.Folder": "Thư mục",
    "kind.File": "Tệp",
    "kind.Clipboard": "Clipboard",
    "kind.System": "Hệ thống",
    "kind.Calc": "Phép tính",
    "tray.open": "Mở Focux",
    "tray.exit": "Thoát",
    "settings.tab.notes": "Có gì mới",
    "updates.label": "Cập nhật",
    "updates.auto": "Tự động",
    "updates.manual": "Thủ công",
    "updates.check": "Kiểm tra cập nhật",
    "updates.checking": "Đang kiểm tra…",
    "updates.restart": "Khởi động lại để cập nhật",
    "updates.ready": "Focux {version} đã sẵn sàng. Khởi động lại để cập nhật.",
    "updates.upToDate": "Focux đang ở bản mới nhất",
    "updates.checkFailed": "Không kiểm tra được cập nhật",
    "updates.installFailed": "Không cập nhật được",
  },
};

export function getCurrentLanguage(): LanguageCode {
  return loadConfig().advanced.language;
}

export function t(
  key: MessageKey,
  lang: LanguageCode = getCurrentLanguage(),
): string {
  return messages[lang][key] ?? messages.en[key] ?? key;
}
