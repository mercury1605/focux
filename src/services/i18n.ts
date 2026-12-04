import { LanguageCode, loadConfig } from "./config";

export type MessageKey =
  | "settings.title"
  | "settings.subtitle"
  | "settings.tab.appearance"
  | "settings.tab.advanced"
  | "settings.tab.shortcut"
  | "settings.save"
  | "settings.back"
  | "settings.startupResolution"
  | "settings.textRed"
  | "settings.textGreen"
  | "settings.textBlue"
  | "settings.textOpacity"
  | "settings.theme"
  | "settings.theme.default"
  | "settings.theme.sky"
  | "settings.theme.aurora"
  | "settings.bgImage"
  | "settings.appFont"
  | "settings.bgBlur"
  | "settings.bgOpacity"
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
  | "search.kind"
  | "search.path"
  | "search.unknownSize"
  | "search.chars"
  | "search.copySuccess"
  | "search.previewUnavailable"
  | "search.previewLoading"
  | "search.previewTruncated"
  | "search.loading"
  | "settings.saved";

const messages: Record<LanguageCode, Record<MessageKey, string>> = {
  en: {
    "settings.title": "Settings",
    "settings.subtitle": "Configure appearance, indexing and shortcuts",
    "settings.tab.appearance": "Appearance",
    "settings.tab.advanced": "Advanced",
    "settings.tab.shortcut": "Shortcut",
    "settings.save": "Save config",
    "settings.back": "Back to launcher",
    "settings.startupResolution": "Startup resolution",
    "settings.textRed": "Text Red",
    "settings.textGreen": "Text Green",
    "settings.textBlue": "Text Blue",
    "settings.textOpacity": "Text Opacity",
    "settings.theme": "Theme",
    "settings.theme.default": "Default",
    "settings.theme.sky": "Sky",
    "settings.theme.aurora": "Aurora",
    "settings.bgImage": "Background image (jpg/png)",
    "settings.appFont": "App font (ttf/otf/woff/woff2)",
    "settings.bgBlur": "Background Blur",
    "settings.bgOpacity": "Background Opacity",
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
    "search.tips.apps": "↑↓ navigate  •  Enter open  •  @c clipboard  •  @d folders  •  @f files  •  @s system  •  = calculate",
    "search.tips.clipboard": "↑↓ navigate  •  Enter / Ctrl+C copy  •  Ctrl+D delete",
    "search.tips.folders": "↑↓ navigate  •  Enter open folder",
    "search.tips.files": "↑↓ navigate  •  Enter open  •  ! prefix for full drive scan",
    "search.mode.apps": "NORMAL",
    "search.mode.clipboard": "CLIPBOARD",
    "search.mode.folders": "FOLDERS",
    "search.mode.files": "FILES",
    "search.placeholder.calc": "Calculate...  (+ - * / % ^ and parentheses)",
    "search.tips.calc": "Enter copy result  •  % remainder  •  ^ power",
    "search.mode.calc": "CALC",
    "search.copyFailed": "Could not copy",
    "search.placeholder.system": "Search system commands...",
    "search.tips.system": "↑↓ navigate  •  Enter run  •  Restart, Shut down, Sign out, Empty Recycle Bin need Enter twice",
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
    "search.kind": "Kind",
    "search.path": "Path",
    "search.unknownSize": "Unknown size",
    "search.chars": "chars",
    "search.copySuccess": "Copied successfully",
    "search.previewUnavailable": "Preview not available",
    "search.previewLoading": "Loading preview...",
    "search.previewTruncated": "(preview truncated)",
    "search.loading": "Loading apps…",
    "settings.saved": "Settings saved",
  },
  vi: {
    "settings.title": "Cài đặt",
    "settings.subtitle": "Tùy chỉnh giao diện, indexing và phím tắt",
    "settings.tab.appearance": "Giao diện",
    "settings.tab.advanced": "Nâng cao",
    "settings.tab.shortcut": "Phím tắt",
    "settings.save": "Lưu cấu hình",
    "settings.back": "Quay lại launcher",
    "settings.startupResolution": "Kích thước khi khởi động",
    "settings.textRed": "Màu chữ - Đỏ",
    "settings.textGreen": "Màu chữ - Xanh lá",
    "settings.textBlue": "Màu chữ - Xanh dương",
    "settings.textOpacity": "Độ mờ chữ",
    "settings.theme": "Chủ đề",
    "settings.theme.default": "Mặc định",
    "settings.theme.sky": "Bầu trời",
    "settings.theme.aurora": "Cực quang",
    "settings.bgImage": "Ảnh nền (jpg/png)",
    "settings.appFont": "Font chữ app (ttf/otf/woff/woff2)",
    "settings.bgBlur": "Độ nhòe ảnh nền",
    "settings.bgOpacity": "Độ mờ ảnh nền",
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
    "shortcut.toggleLauncher": "Hiện/ẩn cửa sổ launcher",
    "shortcut.openSettings": "Mở màn hình cài đặt từ launcher",
    "shortcut.moveSelection": "Di chuyển lựa chọn trong danh sách",
    "shortcut.openSelected": "Mở app/thư mục đang chọn",
    "shortcut.deleteClipboard": "Xóa mục clipboard đang chọn ở chế độ @c",
    "shortcut.hideLauncher": "Ẩn launcher",
    "search.placeholder": "Tìm kiếm...  (@d thư mục, @f file, @c clipboard)",
    "search.footerGuide": "Tab/Shift+Tab di chuyển • Enter mở",
    "search.placeholder.apps": "Tìm kiếm ứng dụng...",
    "search.placeholder.clipboard": "Tìm trong lịch sử clipboard...",
    "search.placeholder.folders": "Tìm kiếm thư mục...",
    "search.placeholder.files": "Tìm kiếm tệp...  (! để quét toàn bộ)",
    "search.tips.apps": "↑↓ điều hướng  •  Enter mở  •  @c clipboard  •  @d thư mục  •  @f tệp  •  @s hệ thống  •  = tính toán",
    "search.tips.clipboard": "↑↓ điều hướng  •  Enter / Ctrl+C sao chép  •  Ctrl+D xóa",
    "search.tips.folders": "↑↓ điều hướng  •  Enter mở thư mục",
    "search.tips.files": "↑↓ điều hướng  •  Enter mở  •  ! để quét toàn bộ ổ đĩa",
    "search.mode.apps": "THƯỜNG",
    "search.mode.clipboard": "CLIPBOARD",
    "search.mode.folders": "THƯ MỤC",
    "search.mode.files": "TỆP",
    "search.placeholder.calc": "Tính toán...  (+ - * / % ^ và dấu ngoặc)",
    "search.tips.calc": "Enter sao chép kết quả  •  % chia lấy dư  •  ^ lũy thừa",
    "search.mode.calc": "TÍNH",
    "search.copyFailed": "Không sao chép được",
    "search.placeholder.system": "Tìm lệnh hệ thống...",
    "search.tips.system": "↑↓ điều hướng  •  Enter chạy  •  Khởi động lại, Tắt máy, Đăng xuất, Dọn thùng rác cần Enter hai lần",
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
    "search.kind": "Loại",
    "search.path": "Đường dẫn",
    "search.unknownSize": "Không rõ dung lượng",
    "search.chars": "ký tự",
    "search.copySuccess": "Đã sao chép thành công",
    "search.previewUnavailable": "Không thể xem trước",
    "search.previewLoading": "Đang tải preview...",
    "search.previewTruncated": "(đã rút gọn)",
    "search.loading": "Đang tải ứng dụng…",
    "settings.saved": "Đã lưu cài đặt",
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
