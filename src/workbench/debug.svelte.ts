import { untrack } from "svelte";
import { debuggerApi, type Action, type Breakpoint, type DebugEvent, type Frame, type Motion, type Register } from "../services/debug";
import { fileUri, relativeUri } from "../services/language";
import { saveSetting, setting } from "../services/settings.svelte";
import type { Scope } from "../services/workspace";
import type { Documents } from "./documents.svelte";
import type { Intelligence } from "./intelligence.svelte";
import type { Layout } from "./layout.svelte";

type Phase = "idle" | "connecting" | "running" | "stopped" | "closing";
const normalize = (path:string)=>path.replaceAll("\\","/").toLowerCase();
const reasons:Record<string,string> = {
  "connected":"已连接", "stopped":"已连接",
  "breakpoint-hit":"命中断点", "end-stepping-range":"单步完成",
  "function-finished":"已跳出函数", "signal-received":"目标暂停",
};

export function createDebug(docs:Documents, layout:Layout, info:Intelligence,
  project:()=>Scope|null, trust:()=>Promise<boolean>,
  open:(scope:Scope,path:string,keep:boolean,line:number)=>Promise<void>) {
  let phase = $state<Phase>("idle");
  let message = $state("");
  let busy = $state(false);
  let port = $state(String(setting("debugPort") ?? 3333));
  let points = $state.raw<Breakpoint[]>([]);
  let frames = $state.raw<Frame[]>([]);
  let registers = $state.raw<Register[]>([]);
  let id = "";
  let needsBinding = false;
  let starting:Promise<void> | undefined;
  const identity = $derived(JSON.stringify(info.context));
  const currentPath = $derived(docs.current?.scope && docs.current.relative &&
    ["c","cpp"].includes(docs.current.mode) ? docs.current.scope.root + "/" + docs.current.relative : "");
  const here = (point:Breakpoint)=>!!currentPath && normalize(point.path)===normalize(currentPath);
  const active = $derived(phase!=="idle");
  function reveal() { layout.openPanel("debug"); }

  function locate(point:Breakpoint) {
    if (!point.path || point.line<1) return;
    for (const scope of [project(),info.source]) {
      if (!scope) continue;
      const path = relativeUri(fileUri(point.path),scope.root);
      if (path) return {scope,path};
    }
  }
  function jump(point:Breakpoint) {
    const target = locate(point);
    if (target) void open(target.scope,target.path,true,point.line);
  }
  function clearStack() {
    frames=[];
    registers=[];
  }
  function reset(text:string) {
    id="";
    busy=false;
    phase="idle";
    message=text;
    clearStack();
    points=points.map(({path,line})=>({path,line}));
  }
  async function stop() {
    if (!active || phase==="closing") return;
    phase="closing";
    const session=id;
    try {
      await starting;
      reset(await debuggerApi.stop(session));
    } catch (e) { reset(String(e)); }
  }
  // Changing the active build, its environment or trust invalidates the symbol file.
  $effect(()=>{
    void identity;
    untrack(()=>{ if (active) void stop(); });
  });
  $effect(()=>{
    void project();
    void info.source;
    untrack(()=>{ points=points.filter(point=>locate(point)); });
  });

  function failed(error:unknown) {
    busy=false;
    message=String(error);
    reveal();
  }
  function send(action:Action) {
    if (busy || !id || phase==="closing") return;
    const session=id;
    busy=true;
    debuggerApi.action(id,action).catch(e=>{ if (session===id) failed(e); });
  }
  function syncPoints() {
    const next=points.find(p=>!p.number);
    if (next) send({kind:"add",path:next.path,line:next.line});
  }
  function receive(event:DebugEvent) {
    switch (event.kind) {
      case "running":
        busy=false;
        phase="running";
        message="";
        clearStack();
        break;
      case "stopped": {
        phase="stopped";
        busy=false;
        message=reasons[event.reason] ?? event.reason;
        if (needsBinding) {
          needsBinding=false;
          syncPoints();
        }
        break;
      }
      case "added":
        busy=false;
        points=points.map(p=>p.line===event.line && p.path===event.path ? {...p,number:event.number} : p);
        syncPoints();
        break;
      case "removed":
        busy=false;
        points=points.filter(p=>p.number!==event.number);
        break;
      case "stack":
        if (phase==="stopped") {
          frames=event.frames;
          if (frames[0]) jump(frames[0]);
        }
        break;
      case "registers": if (phase==="stopped") registers=event.registers; break;
      case "error": failed(event.message); break;
      case "closed": reset(event.message); reveal(); break;
    }
  }
  async function start() {
    reveal();
    if (active) return;
    if (!project()) return failed("请先打开工程");
    if (!/^\d+$/.test(port) || +port<1 || +port>65535) return failed("端口范围为 1–65535");
    if (!await trust() || active) return;
    const ctx=info.context;
    if (!ctx) return failed(info.reason);
    if (docs.unsaved.length) return failed("请先保存更改，并确认固件和构建产物一致");
    if (!ctx.input.gdb?.trim()) return failed("请在构建配置对应的「Zephyr 环境」中选择 GDB");
    const session=crypto.randomUUID();
    id=session;
    needsBinding=true;
    phase="connecting";
    message="";
    void saveSetting("debugPort",+port);
    starting=debuggerApi.start(session,ctx,+port,event=>{
      if (session===id && phase!=="closing") receive(event);
    });
    try { await starting; }
    catch (e) { if (session===id) reset(String(e)); }
  }
  function move(kind:Motion) {
    if (phase!==(kind==="pause" ? "running" : "stopped") || busy) return;
    if (kind!=="pause" && points.some(p=>!p.number))
      return failed("存在未绑定的断点，请移除或重新设置");
    send({kind});
  }
  function remove(point:Breakpoint) {
    if (busy || (active && phase!=="stopped")) return;
    if (point.number) send({kind:"remove",number:point.number});
    else points=points.filter(p=>p!==point);
  }
  function toggle(line=docs.line) {
    if (!currentPath || !locate({path:currentPath,line})) return;
    if (busy || (active && phase!=="stopped")) {
      message="请等待目标暂停后再修改断点";
      return reveal();
    }
    const old=points.find(p=>here(p) && p.line===line);
    if (old) return remove(old);
    points=[...points,{path:currentPath,line}];
    if (active) syncPoints();
  }
  return {
    get phase(){return phase;}, get active(){return active;}, get busy(){return busy;},
    get port(){return port;}, set port(value:string){if (!active) port=value;},
    get message(){return message;}, get points(){return points;},
    get frames(){return frames;}, get registers(){return registers;},
    get markers(){return points.filter(here);},
    get execution(){return frames[0] && here(frames[0]) ? frames[0].line : undefined;},
    reveal, start, stop, move, toggle, remove, jump, canJump:(point:Breakpoint)=>!!locate(point),
    resume:()=>active ? move("continue") : void start(),
  };
}
export type DebugController=ReturnType<typeof createDebug>;
