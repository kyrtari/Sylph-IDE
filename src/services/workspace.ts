import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import type { EditorFile } from "../workbench/sample";

export type Scope = { root: string; source: boolean };
export type Entry = { name: string; dir: boolean };
export type Operation = "file" | "folder" | "rename" | "delete";
export type Hit = { path: string; line: number; text: string };
export type Matches = { hits: Hit[]; truncated: boolean; skipped: number };
export type Check = {
  path: string | null;
  message: string;
  candidates: string[];
  version?: string | null;
  conflict?: string | null;
  detail?: string | null;
};
export type ToolInfo = { path: string; version?: string | null; conflict?: string | null };
export type WorkspaceInfo = {
  configured: string | null;
  topdir: string | null;
  expected_source: string | null;
  source: string | null;
  ok: boolean;
  message: string;
};
export type WestInfo = {
  present: boolean;
  version: string | null;
  build_ok: boolean;
  flash_ok: boolean;
  message: string;
};
export type EnvSnapshot = {
  id: string;
  created_at: number;
  inputs: Record<string, string>;
  tools: Record<string, ToolInfo>;
  paths: Record<string, string>;
  env: Record<string, string>;
  path_prefix: string[];
  conflicts: Record<string, string>;
  workspace: WorkspaceInfo;
  west: WestInfo;
  boards: string[];
  build_ok: boolean;
  build_message: string;
  flash_ok: boolean;
  flash_message: string;
  checks: Record<string, Check>;
};
type Disk = { text: string; version: string; eol: string; bom: boolean; readonly: string | null };
export type Suggestion = { value: string; source: string; detail?: string | null };
export type FieldDiscovery = { suggestions: Suggestion[]; notes: string[] };
export type Discovery = { fields: Record<string, FieldDiscovery>; notes: string[] };

export function base(path: string) { return path.split(/[\\/]/).pop() ?? path; }
export function parent(path: string) { return path.slice(0, Math.max(0, path.lastIndexOf("/"))); }
export function join(dir: string, name: string) { return dir ? dir + "/" + name : name; }
export function key(scope: Scope, path: string) {
  return (scope.source ? "source:" : "project:") + scope.root + "/" + path;
}

function language(path: string) {
  if (/\.([ch])$/i.test(path)) return ["C", "c"];
  if (/\.(cpp|cxx|cc|hpp|hh)$/i.test(path)) return ["C++", "cpp"];
  if (/^(?:Kconfig(?:\..+)?|.+\.conf|\.config|.+_defconfig|defconfig)$/i.test(base(path))) return ["Kconfig", "kconfig"];
  if (/\.ini$/i.test(path)) return ["INI", "ini"];
  if (/^(?:CMakeLists\.txt|.+\.cmake)(?:\.in)?$/i.test(base(path))) return ["CMake", "cmake"];
  return ["纯文本", "plaintext"];
}

export const disk = {
  desktop: isTauri(),
  pick: (file = false) => invoke<string | null>("pick_path", { file }),
  activate: (path: string, source = false) => invoke<Scope | null>("activate_root", { path, source }),
  list: (scope: Scope, path: string) => invoke<Entry[]>("list_directory", { scope, path }),
  async read(scope: Scope, relative: string): Promise<EditorFile> {
    const {text, ...meta} = await invoke<Disk>("read_document", {scope, path: relative});
    const [languageName, mode] = language(relative);
    return {
      ...meta, name: base(relative), path: key(scope, relative), relative, scope, source: text,
      readonly: meta.readonly || (scope.source ? "Zephyr 源码只读" : null),
      language: languageName, mode,
      get lines() { return text.split(/\r?\n/); },
    };
  },
  write: (scope: Scope, path: string, version: string, text: string, bom: boolean) =>
    invoke<string>("write_document", { scope, path, version, text, bom }),
  change: (scope: Scope, action: Operation, path: string, to = "") =>
    invoke<void>("manage_entry", {scope, action, path, to}),
  cancel: () => invoke<number>("cancel_search"),
  search: (scope: Scope, ticket: number, query: string, names: boolean, exclude: string[], report: (hits:Hit[])=>void) => {
    const progress = new Channel<Hit[]>();
    progress.onmessage = report;
    return invoke<Matches>("search_files", { scope, ticket, query, names, exclude, progress });
  },
  check: (input: Record<string,string>) => invoke<Record<string,Check>>("check_environment", {input}),
  discover: (profiles: { name: string; input: Record<string,string> }[]) =>
    invoke<Discovery>("discover_environment", { profiles }),
  probe: (input: Record<string,string>, taskId?: string) => invoke<EnvSnapshot>("probe_environment", { input, taskId }),
  setTrust: (root: string, trusted: boolean) => invoke<void>("set_trust", { root, trusted }),
};
