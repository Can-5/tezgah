import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Risk = "only_here" | "unpushed" | "uncommitted" | "unknown" | "backed_up" | "safe";
export type LeftoverKind = "build" | "packages" | "cache";
export type Language = "system" | "tr" | "en";

export interface Commit { id: string; subject: string; time: number }

export interface Repo {
  state: "repo";
  inside: string | null;
  branch: string | null;
  remote: string | null;
  remote_here: boolean;
  commits: boolean;
  unpushed: Commit[];
  unpushed_total: number;
  changed: string[];
  changed_total: number;
  untracked: string[];
  untracked_total: number;
  stashes: number;
}

export type Git = { state: "none" } | { state: "failed"; message: string } | Repo;

export interface Leftover { path: string; name: string; kind: LeftoverKind; bytes: number }

export interface Ignored { name: string; bytes: number }
export interface Inner { name: string; risk: Risk }
export interface Backup { file: string; time: number; bytes: number }
export interface Saved { backup: Backup; files: number }
export interface SharedCache { tool: string; path: string; bytes: number }

export interface Project {
  path: string;
  name: string;
  risk: Risk;
  git: Git;
  work_bytes: number;
  files: number;
  leftovers: Leftover[];
  compressed: boolean;
  ignored: Ignored[];
  ignored_total: number;
  ignored_bytes: number;
  inner: Inner[];
  backup: Backup | null;
  last_activity: number;
  secrets: string[];
  unreadable: number;
}

export interface Settings { roots: string[]; hidden: string[]; language: Language; backup_folder: string | null }
export interface Initial { settings: Settings; home: string; suggestions: string[]; version: string; system: string }
export interface Found { scan: number; total: number; project: Project }

export interface RemoveError {
  code: "not_allowed" | "not_leftover" | "tracked" | "in_use" | "failed";
  detail?: string;
}

export interface BackupError {
  code: "not_allowed" | "same_disk" | "stopped" | "unreadable" | "failed";
  detail?: string;
}

export const api = {
  initial: () => invoke<Initial>("initial"),
  scan: (scan: number) => invoke<boolean>("scan", { scan }),
  onFound: (f: (found: Found) => void) => listen<Found>("found", (e) => f(e.payload)),
  addRoot: (title: string) => invoke<Settings | null>("add_root", { title }),
  useRoot: (folder: string) => invoke<Settings>("use_root", { folder }),
  dropRoot: (folder: string) => invoke<Settings>("drop_root", { folder }),
  setHidden: (project: string, hidden: boolean) => invoke<Settings>("set_hidden", { project, hidden }),
  setLanguage: (language: Language) => invoke<Settings>("set_language", { language }),
  remove: (path: string) => invoke<number>("remove", { path }),
  sharedCaches: () => invoke<SharedCache[]>("shared_caches"),
  removeShared: (tool: string) => invoke<number>("remove_shared", { tool }),
  freeSpace: () => invoke<number | null>("free_space"),
  chooseBackupFolder: (title: string) => invoke<Settings | null>("choose_backup_folder", { title }),
  backup: (project: string) => invoke<Saved>("backup", { project, offset: -60 * new Date().getTimezoneOffset() }),
  stopBackup: () => invoke<void>("stop_backup"),
  onCopied: (f: (bytes: number) => void) => listen<number>("copied", (e) => f(e.payload)),
  open: (path: string, place: "files" | "terminal") => invoke<void>("open", { path, place }),
};
