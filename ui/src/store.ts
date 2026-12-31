import { createMemo, createSignal } from "solid-js";
import { createStore, produce } from "solid-js/store";
import { api, type Initial, type Project, type Risk, type Settings } from "./api";
import { pick, size as formatSize, ago as formatAgo, summary as summarise } from "./text";

export type Filter = Risk | "all";
export type Sort = "risk" | "leftovers" | "recent" | "name";
export const RISKS: Risk[] = ["only_here", "unpushed", "uncommitted", "unknown", "backed_up", "safe"];

const [initial, setInitial] = createSignal<Initial>();
const [settings, setSettings] = createSignal<Settings>({ roots: [], hidden: [], language: "system", backup_folder: null });
const [projects, setProjects] = createStore<Project[]>([]);
const [progress, setProgress] = createSignal<{ done: number; total: number } | null>(null);
const [error, setError] = createSignal<string | null>(null);
const [selected, select] = createSignal<string | null>(null);
const [query, setQuery] = createSignal("");
const [filter, setFilter] = createSignal<Filter>("all");
const [sort, setSort] = createSignal<Sort>("risk");
/** Which leftovers the clean-up sheet starts with: null is closed. */
const [sheet, setSheet] = createSignal<string[] | null>(null);

/** The same for the backup sheet. Empty means everything at risk. */
const [backupSheet, setBackupSheet] = createSignal<string[] | null>(null);

const lang = createMemo(() => pick(settings().language));
export const t = () => lang().t;
export const code = () => lang().code;
export const size = (bytes: number) => formatSize(code(), bytes);
export const ago = (time: number) => formatAgo(code(), time);

export const summary = (p: Project) => summarise(t(), p, code());

export const leftoverBytes = (p: Project) => p.leftovers.reduce((n, l) => n + l.bytes, 0);
const plain = (s: string) => s.toLocaleLowerCase("tr").normalize("NFD").replace(/\p{M}/gu, "").replace(/ı/g, "i");

const visible = createMemo(() => projects.filter((p) => !settings().hidden.includes(p.path)));
const counts = createMemo(() => {
  const n: Record<Filter, number> = { all: 0, only_here: 0, unpushed: 0, uncommitted: 0, unknown: 0, backed_up: 0, safe: 0 };
  for (const p of visible()) {
    n.all++;
    n[p.risk]++;
  }
  return n;
});
const listed = createMemo(() => {
  const q = plain(query().trim());
  const by: Record<Sort, (a: Project, b: Project) => number> = {
    risk: (a, b) => RISKS.indexOf(a.risk) - RISKS.indexOf(b.risk) || b.last_activity - a.last_activity,
    leftovers: (a, b) => leftoverBytes(b) - leftoverBytes(a),
    recent: (a, b) => b.last_activity - a.last_activity,
    name: () => 0,
  };
  return visible()
    .filter((p) => (filter() === "all" || p.risk === filter()) && plain(p.name).includes(q))
    .sort((a, b) => by[sort()](a, b) || a.name.localeCompare(b.name, code()));
});
const current = createMemo(() => visible().find((p) => p.path === selected()));

let number = 0;
let waiting: Project[] = [];

async function rescan() {
  const mine = ++number;
  waiting = [];
  setError(null);
  if (!settings().roots.length) {
    setProjects([]);
    setProgress(null);
    return;
  }
  setProgress({ done: 0, total: 0 });
  try {
    // The old list stays until the new one is complete, so nothing jumps about.
    const complete = await api.scan(mine);
    if (mine !== number || !complete) return;
    setProjects(waiting);
  } catch (e) {
    if (mine === number) setError(String(e));
  }
  if (mine === number) setProgress(null);
}

export async function start() {
  try {
    await api.onFound(({ scan, total, project }) => {
      if (scan !== number) return;
      waiting.push(project);
      setProgress({ done: waiting.length, total });
    });
    const i = await api.initial();
    setInitial(i);
    setSettings(i.settings);
    await rescan();
  } catch (e) {
    setError(String(e));
  }
}

/** Settings that Rust changed by itself, and a new scan. */
export async function reload() {
  await change(api.initial().then((i) => i.settings), true);
}

/** Runs a settings command and shows its result. */
export async function change(action: Promise<Settings | null>, scan = false) {
  try {
    const s = await action;
    if (!s) return;
    setSettings(s);
    if (scan) await rescan();
  } catch (e) {
    setError(String(e));
  }
}

export function forget(leftover: string) {
  setProjects(
    (p) => p.leftovers.some((l) => l.path === leftover),
    produce((p) => (p.leftovers = p.leftovers.filter((l) => l.path !== leftover))),
  );
}

export {
  initial, settings, progress, error, setError, selected, select, query, setQuery, filter, setFilter, sort, setSort,
  sheet, setSheet, backupSheet, setBackupSheet, visible, counts, listed, current, rescan,
};
