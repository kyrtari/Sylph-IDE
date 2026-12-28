import type { Documents } from "./documents.svelte";
import type { Layout } from "./layout.svelte";
import type { Position } from "./sample";
import type { Scope } from "../services/workspace";

type OpenFile = { relative: string; source?: string; position?: Position; active: boolean; preview: boolean };
type Session = { environment?: string; files: OpenFile[]; layout: ReturnType<Layout["snapshot"]> };
type Store = { last?: string; recent: string[]; projects: Record<string,Session> };
const storage = "sylph.sessions.v1";

export function loadSessions(): Store {
  try {
    const saved = JSON.parse(localStorage.getItem(storage) ?? "null");
    if (Array.isArray(saved?.recent) && saved.projects) return saved;
  } catch { /* A new session is still usable. */ }
  return { recent: [], projects: {} };
}

export function rememberProject(store: Store, project: Scope, docs: Documents, layout: Layout, environment?: string) {
  const files: OpenFile[] = [];
  for (const tab of docs.tabs) {
    if (tab.kind !== "file" || !tab.file.scope || !tab.file.relative) continue;
    const file = tab.file;
    files.push({
      relative: tab.file.relative, source: tab.file.scope.source ? tab.file.scope.root : undefined,
      active: tab === docs.lastFile, preview: tab === docs.preview,
      position: docs.editor?.position(file) ?? file.position,
    });
  }
  store.projects[project.root] = {environment, files, layout: layout.snapshot()};
}

export function persist(store: Store) {
  for (const root of Object.keys(store.projects)) if (!store.recent.includes(root)) delete store.projects[root];
  localStorage.setItem(storage, JSON.stringify(store));
}
