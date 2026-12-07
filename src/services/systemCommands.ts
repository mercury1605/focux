// The `@s` mode: a fixed list of system commands. The backend accepts only these ids.
import type { AppInfo } from "./commands";
import { LanguageCode } from "./config";
import { MessageKey, t } from "./i18n";

interface SystemCommand {
  id: string;
  key: MessageKey;
  english: string; // matched in every language, so English muscle memory keeps working
  confirm: boolean; // closes apps or deletes data: needs a second Enter
}

const SYSTEM_COMMANDS: SystemCommand[] = [
  { id: "lock", key: "system.lock", english: "Lock", confirm: false },
  { id: "sleep", key: "system.sleep", english: "Sleep", confirm: false },
  { id: "restart", key: "system.restart", english: "Restart", confirm: true },
  { id: "shutdown", key: "system.shutdown", english: "Shut down", confirm: true },
  { id: "signout", key: "system.signout", english: "Sign out", confirm: true },
  { id: "empty-recycle-bin", key: "system.emptyRecycleBin", english: "Empty Recycle Bin", confirm: true },
];

export function needsConfirmation(id: string): boolean {
  return SYSTEM_COMMANDS.find((c) => c.id === id)?.confirm ?? true;
}

// Items carry the command id in `entryId`, the id of an item within its mode.
export function searchSystemCommands(query: string, lang: LanguageCode): AppInfo[] {
  const q = query.trim().toLowerCase();
  return SYSTEM_COMMANDS.filter(
    (c) =>
      t(c.key, lang).toLowerCase().includes(q) ||
      c.english.toLowerCase().includes(q),
  ).map((c) => ({ name: t(c.key, lang), path: "", kind: "System", entryId: c.id }));
}
