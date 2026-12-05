// How often and how recently each app was launched, so the launcher can put them first.
// Kept on this machine only (localStorage), keyed by app path.

export const USAGE_KEY = "focux_app_usage_v1";
const MAX_TRACKED_APPS = 300;
const DAY_MS = 24 * 60 * 60 * 1000;

interface Usage {
  count: number;
  last: number; // epoch ms
}

type UsageMap = Record<string, Usage>;

function load(): UsageMap {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(USAGE_KEY) ?? "{}");
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) return {};
    const out: UsageMap = {};
    for (const [path, u] of Object.entries(parsed as Record<string, unknown>)) {
      const { count, last } = (u ?? {}) as Partial<Usage>;
      if (Number.isFinite(count) && Number.isFinite(last)) {
        out[path] = { count: count!, last: last! };
      }
    }
    return out;
  } catch {
    return {}; // corrupt or hand-edited: start over rather than break search
  }
}

export function recordLaunch(path: string, now = Date.now()): void {
  const usage = load();
  const prev = usage[path];
  usage[path] = { count: (prev?.count ?? 0) + 1, last: now };

  // Bounded: forget the least recently launched apps.
  const kept = Object.entries(usage)
    .sort(([, a], [, b]) => b.last - a.last)
    .slice(0, MAX_TRACKED_APPS);
  try {
    localStorage.setItem(USAGE_KEY, JSON.stringify(Object.fromEntries(kept)));
  } catch (e) {
    console.warn("Could not save app usage", e);
  }
}

// Launch count weighted by recency (frecency); 0 for apps never launched.
export function usageScores(now = Date.now()): Map<string, number> {
  const scores = new Map<string, number>();
  for (const [path, { count, last }] of Object.entries(load())) {
    const days = (now - last) / DAY_MS;
    const weight = days < 1 ? 100 : days < 7 ? 70 : days < 30 ? 50 : days < 90 ? 30 : 10;
    scores.set(path, count * weight);
  }
  return scores;
}
