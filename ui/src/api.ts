import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type Risk = "only_here" | "unpushed" | "uncommitted" | "unknown" | "safe";
export type LeftoverKind = "build" | "packages" | "cache";
export type Language = "system" | "tr" | "en";

export interface Commit { id: string; subject: string; time: number }

export interface Repo {
  state: "repo";
  inside: string | null;
  branch: string | null;
  remote: string | null;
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

export interface Project {
  path: string;
  name: string;
  risk: Risk;
  git: Git;
  work_bytes: number;
  files: number;
  leftovers: Leftover[];
  compressed: boolean;
  last_activity: number;
  secrets: string[];
  unreadable: number;
}

export interface Settings { roots: string[]; hidden: string[]; language: Language }
export interface Initial { settings: Settings; home: string; suggestions: string[]; version: string; system: string }
export interface Found { scan: number; total: number; project: Project }

export interface RemoveError {
  code: "not_allowed" | "not_leftover" | "tracked" | "in_use" | "failed";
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
  open: (path: string, place: "files" | "terminal") => invoke<void>("open", { path, place }),
};
