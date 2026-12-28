import { tick } from "svelte";
import { base, disk, join, key, parent, type Operation, type Scope } from "../services/workspace";
import type { Documents, Tab } from "./documents.svelte";
import type { Layout } from "./layout.svelte";
import type { EditorFile } from "./sample";
import { createEnvironments } from "./environments.svelte";
import { loadSessions, persist, rememberProject } from "./sessions";

type Prompt = {kind: "project" | "copy" | Operation; path: string; value: string; file?: EditorFile};
type Conflict = {file: EditorFile; reason: string};

export function createWorkspace(docs: Documents, layout: Layout, append: (text:string,error?:boolean)=>void) {
  const store = loadSessions();
  let recent = $state.raw(store.recent);
  let project = $state.raw<Scope | null>(null);
  let prompt = $state.raw<Prompt>();
  let conflict = $state.raw<Conflict>();
  let loading = $state(false);
  let revision = $state(0);
  let opening = 0;
  let ready = false;
  function notify(message:string, error=false) {
    append(message,error);
    if (error) layout.showOutput();
  }
  const env = createEnvironments(notify);

  function remember() {
    if (!ready || !disk.desktop || loading) return;
    if (project) rememberProject(store,project,docs,layout,env.current?.name);
    store.last = project?.root;
    store.recent = recent;
    try { persist(store); } catch { notify("无法保存本机会话",true); }
  }

  async function restoreTabs(scope:Scope) {
    const session = store.projects[scope.root];
    layout.restore(session?.layout);
    if (!session?.files.length) return;
    let active: EditorFile | undefined;
    const loaded: {file:EditorFile; preview:boolean}[] = [];
    for (const saved of session.files) {
      const root = saved.source ? env.source : scope;
      if (!root || (saved.source && saved.source !== root.root)) continue;
      try {
        const file = await disk.read(root,saved.relative);
        file.position = saved.position;
        loaded.push({file,preview:saved.preview});
        if (saved.active) active=file;
      } catch (e) { notify("无法恢复 " + saved.relative + " · " + String(e),true); }
    }
    for (const {file,preview} of loaded) docs.open(file,undefined,preview);
    if (active) docs.peek(active);
  }

  async function switchTo(path:string, startup=false) {
    if (loading || docs.saving) return;
    remember();
    loading = true;
    opening++;
    try {
      const next = await disk.activate(path);
      project = next;
      docs.reset();
      await tick();
      if (next) {
        recent = [next.root,...recent.filter(item => item.toLowerCase() !== next.root.toLowerCase())].slice(0,10);
        await env.restore(store.projects[next.root]?.environment);
        await restoreTabs(next);
        if (!docs.tabs.length) docs.page("welcome");
        notify("已打开工程 · " + next.root);
      } else {
        docs.page("welcome");
        layout.showSide("zephyr");
        notify("工程已关闭");
      }
      revision++;
    } catch(e) {
      if (startup) {
        docs.page("welcome");
        await env.restore();
      }
      notify("打开失败 · " + path + " · " + String(e),true);
    } finally {
      loading = false;
      ready = true;
      remember();
    }
  }

  function request(path: string) {
    if (loading || docs.saving || env.busy) return;
    if (project?.root === path) { layout.showSide("files"); return; }
    docs.requestSwitch(() => { void switchTo(path); });
  }
  async function start() {
    if (!disk.desktop) return;
    if (store.last) await switchTo(store.last,true);
    else {
      await env.restore();
      ready = true;
    }
  }

  async function open(scope: Scope, relative: string, keep=false, line?: number) {
    if (loading) return;
    const task = ++opening;
    try {
      const file = docs.find(key(scope,relative)) ?? await disk.read(scope,relative);
      if (task !== opening || scope.root !== (scope.source ? env.source : project)?.root) return;
      docs.open(file,line,!keep);
    } catch(e) { if (task===opening) notify(relative + " · " + String(e),true); }
  }

  async function save(file = docs.current):Promise<boolean> {
    if (!file || docs.saving || loading) return false;
    if (!file.scope || !file.relative) {
      layout.showOutput();
      notify("示例只在内存中编辑，无法保存到磁盘。请在关闭前复制需要保留的内容。");
      return false;
    }
    if (file.readonly) {notify(file.readonly,true);return false;}
    if (!docs.unsaved.some(tab => tab.kind === "file" && tab.file === file)) return true;
    const snapshot = docs.editor?.snapshot(file);
    if (!snapshot || !file.version) return false;
    docs.saving = true;
    try {
      file.version = await disk.write(file.scope,file.relative,file.version,snapshot.text,!!file.bom);
      docs.editor?.saved(file,snapshot.id);
      notify("已保存 · " + file.relative);
      return true;
    } catch (e) {
      conflict = {file,reason:String(e)};
      notify("保存失败 · " + file.relative + " · " + String(e),true);
      return false;
    } finally { docs.saving = false; }
  }

  async function saveAll(tabs:Tab[] = docs.unsaved):Promise<boolean> {
    for (const tab of tabs) {
      if (tab.kind === "file" && docs.modified(tab) && !await save(tab.file)) return false;
    }
    return !tabs.some(t => docs.modified(t));
  }

  async function reload(file:EditorFile) {
    if (!file.scope || !file.relative) return;
    conflict = undefined;
    const tab=docs.tabs.find(t=>t.kind==="file" && t.file===file);
    if (!tab) return;
    const original=docs.editor?.snapshot(file)?.id;
    try {
      const fresh=await disk.read(file.scope,file.relative);
      if (!docs.tabs.includes(tab)) return;
      if (docs.editor?.snapshot(file)?.id !== original) {
        notify("读取期间发生了编辑，已取消重新加载。",true);
        return;
      }
      fresh.position=docs.editor?.position(file);
      docs.remove(tab);
      await tick();
      docs.open(fresh);
    } catch(e) { notify("重新加载失败 · "+String(e),true); }
  }

  function ask(kind:Prompt["kind"], path="", file?:EditorFile) {
    if (loading || docs.saving) return;
    conflict = undefined;
    const value = kind==="rename" ? base(path) : kind==="copy" ? file?.relative ?? "" : "";
    prompt={kind,path,file,value};
  }

  async function submit(value:string) {
    const task=prompt;
    if (!task || docs.saving) return;
    value=value.trim();
    if (!value && task.kind!=="delete") throw new Error("请输入名称或路径");
    if (task.kind==="project") { prompt=undefined; request(value); return; }
    if (!project) return;
    const {kind,path,file}=task;
    if (kind!=="copy" && /[\\/]/.test(value)) throw new Error("名称不能包含目录分隔符");
    const affected=docs.tabs.filter(t=>t.kind==="file" && t.file.scope?.root===project?.root &&
      (t.file.relative===path || t.file.relative?.startsWith(path+"/")));
    if ((kind==="rename" || kind==="delete") && affected.some(docs.modified))
      throw new Error("请先保存或关闭此路径下有修改的标签");
    const dest=kind==="copy" ? value.replaceAll("\\","/") : join(kind==="rename"?parent(path):path,value);
    docs.saving=true;
    try {
      if (kind==="copy" && file) {
        const snapshot=docs.editor?.snapshot(file);
        if (!snapshot) throw new Error("编辑器尚未就绪");
        await disk.write(project,dest,"",snapshot.text,!!file.bom);
        notify("已保存副本 · " + dest);
      } else if (kind !== "copy") {
        const from=kind==="file"||kind==="folder" ? dest : path;
        await disk.change(project,kind,from,dest);
        if (kind==="rename" || kind==="delete") {
          for (const t of affected) {
            if (!docs.modified(t)) docs.remove(t);
          }
        }
      }
      prompt=undefined;
      revision++;
      await tick();
      if (kind==="file" || kind==="copy" || (kind==="rename" && affected.some(t=>t.kind==="file" && t.file.relative===path))) {
        await open(project,dest,true);
      }
    } finally {docs.saving=false;}
  }

  return {
    env, start, remember, open, request, save, saveAll, reload, ask, submit,
    get desktop() {return disk.desktop;},
    get project() {return project;}, get recent() {return recent;},
    get revision() {return revision;}, refresh(){ revision++; },
    get loading(){return loading;},
    get prompt(){return prompt;}, get conflict(){return conflict;},
    cancel(){prompt=undefined;conflict=undefined;},
  };
}
export type Workspace = ReturnType<typeof createWorkspace>;
