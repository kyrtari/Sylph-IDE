import type { EditorFile } from "./sample";
import type { EditorBridge } from "../editor/monaco";

const pages = {
  welcome: "欢迎",
  settings: "工作台设置",
  runtime: "运行信息",
  environment: "Zephyr 环境",
  build: "构建配置",
};
export type Page = keyof typeof pages;
export type Tab =
  | { kind: "page"; id: Page; title: string }
  | { kind: "file"; id: string; title: string; file: EditorFile };
type CloseRequest =
  | { kind: "tab"; tab: Tab }
  | { kind: "switch"; proceed: () => void }
  | { kind: "build"; proceed: () => void }
  | { kind: "window"; quit: () => void };

export function createDocuments() {
  let tabs = $state.raw<Tab[]>([]);
  // Activation history is separate from the visible tab order.
  let history = $state.raw<Tab[]>([]);
  const active = $derived(history[0] as Tab | undefined);
  const current = $derived(active?.kind === "file" ? active.file : undefined);
  const dirty = $state<Record<string, boolean>>({});
  const modified = (tab: Tab) => tab.kind === "file" && !!dirty[tab.file.path];
  const unsaved = $derived(tabs.filter(modified));
  let preview = $state.raw<Tab>();
  let line = $state(1);
  let column = $state(1);
  let jump = $state.raw<{ file: EditorFile; line?: number; column?:number }>();
  let revision = $state(0);
  let pending = $state.raw<CloseRequest>();
  let bridge: EditorBridge | undefined;
  let saving = $state(false);

  function activate(tab: Tab) {
    if (active === tab) return;
    history = [tab, ...history.filter(item => item !== tab)];
  }

  function openTab(tab: Tab, temporary = false) {
    const existing = tabs.find(item => item.id === tab.id);
    if (existing) {
      if (!temporary) keep(existing);
      activate(existing);
      return;
    }
    // A preview has a single slot. Replace it in place without disturbing the other tabs.
    const slot = temporary && preview ? tabs.indexOf(preview) : -1;
    if (slot >= 0) {
      history = history.filter(item => item !== preview);
      tabs = tabs.map((item, index) => index === slot ? tab : item);
    } else {
      tabs = [...tabs, tab];
    }
    if (temporary) preview = tab;
    activate(tab);
  }

  function page(id: Page) {
    openTab({ kind: "page", id, title: pages[id] });
  }

  // Only the display order changes. Keep the model, preview slot and MRU intact.
  function moveTab(from: number, to: number) {
    if (from === to || !tabs[from] || !tabs[to] || pending) return;
    const next = tabs.slice();
    next.splice(to, 0, ...next.splice(from, 1));
    tabs = next;
  }

  function keep(tab = active) {
    if (preview === tab) preview = undefined;
  }

  function open(file: EditorFile, line?: number, temporary = false, column?:number) {
    openTab({ kind: "file", id: "file:" + file.path, title: file.name, file }, temporary);
    jump = { file, line, column };
  }

  function close(tab = active) {
    if (pending || saving) return;
    if (tab && modified(tab)) {
      pending = { kind: "tab", tab };
      return;
    }
    remove(tab);
  }

  function remove(tab?: Tab) {
    if (!tab) return;
    keep(tab);
    tabs = tabs.filter(item => item !== tab);
    history = history.filter(item => item !== tab);
    if (tab.kind === "file") {
      delete dirty[tab.file.path];
      if (jump?.file === tab.file) jump = undefined;
      revision++;
    }
  }

  page("welcome");
  return {
    get tabs() { return tabs; },
    get active() { return active; },
    get lastFile() { return history.find(t => t.kind === "file" && t.file.scope); },
    get current() { return current; },
    get line() { return line; },
    get column() { return column; },
    get jump() { return jump; },
    get pending() { return pending; },
    get saving() { return saving; },
    set saving(value: boolean) { saving = value; },
    get unsaved() { return unsaved; },
    get preview() { return preview; },
    peek(file: EditorFile, line?: number) { open(file, line, true); },
    find(path: string) {
      const item = tabs.find(tab => tab.kind === "file" && tab.file.path === path);
      return item?.kind === "file" ? item.file : undefined;
    },
    reset() { tabs = []; history = []; pending = undefined; preview = undefined; jump = undefined;
      for (const k of Object.keys(dirty)) delete dirty[k]; revision++; },
    requestSwitch(proceed: () => void) {
      if (unsaved.length) pending = { kind: "switch", proceed };
      else proceed();
    },
    requestBuild(proceed: () => void) {
      if (unsaved.length) pending = { kind: "build", proceed };
      else proceed();
    },
    remove,
    keep,
    requestExit(quit: () => void) {
      if (!pending) pending = { kind: "window", quit };
    },
    resolveClose(discard: boolean) {
      const request = pending;
      pending = undefined;
      if (!discard || !request) return;
      if (request.kind === "window") request.quit();
      else if (request.kind === "switch") request.proceed();
      else if (request.kind === "build") request.proceed();
      else remove(request.tab);
    },
    cursor(row: number, col: number) { line = row; column = col; },
    changed(file: EditorFile, modified: boolean) {
      if (modified && preview?.kind === "file" && preview.file.path === file.path) keep(preview);
      dirty[file.path] = modified;
      revision++;
    },
    modified,
    attach(editor?: EditorBridge) { bridge = editor; },
    get editor() { return bridge; },
    get revision() { return revision; },
    searchLines(file: EditorFile) {
      // Only the active search view subscribes to changes. Text stays in Monaco.
      void revision;
      return tabs.some(tab => tab.kind === "file" && tab.file === file)
        ? bridge?.lines(file) ?? file.lines : file.lines;
    },
    cycle(step: number) {
      if (active) activate(tabs[(tabs.indexOf(active) + step + tabs.length) % tabs.length]);
    },
    moveTab,
    moveActive(step: number) {
      if (!active) return;
      const index = tabs.indexOf(active);
      moveTab(index, index + step);
    },
    open, page, activate, close,
  };
}

export type Documents = ReturnType<typeof createDocuments>;
