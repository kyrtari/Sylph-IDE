<script lang="ts">
  import {onDestroy,tick} from "svelte";
  import type {Terminal} from "@xterm/xterm";
  import type {FitAddon} from "@xterm/addon-fit";
  import {openSession,type Session} from "../services/sessions";
  import type {Workspace} from "./workspace.svelte";

  let {ws,visible,dark}:{ws:Workspace;visible:boolean;dark:boolean}=$props();
  function palette() {
    const style = getComputedStyle(document.documentElement);
    const read = (name: string, fallback: string) => style.getPropertyValue(name).trim() || fallback;
    return {
      background: read("--canvas", "#10191f"),
      foreground: read("--text", "#d7e5e9"),
      cursor: read("--accent", "#60d9bc"),
      selectionBackground: read("--terminal-selection", "#235256"),
    };
  }
  $effect(()=>{
    void dark;
    const theme = palette();
    if (terminal) terminal.options.theme = theme;
  });
  let host:HTMLDivElement;
  let terminal:Terminal|undefined;
  let fit:FitAddon|undefined;
  let observer:ResizeObserver|undefined;
  let session=$state.raw<Session>();
  let busy=$state(false);
  let label=$state("");
  let status=$state("");
  let disposed=false;
  let envName=$derived(ws.build.current?.env || ws.env.current?.name || "");
  const error=(e:unknown)=>{status=String(e);};
  function resize(){
    if(host?.clientWidth && host?.clientHeight) fit?.fit();
  }
  $effect(()=>{
    if(visible && session) void tick().then(()=>{resize();terminal?.focus();});
  });
  async function start(bare=false){
    const root=ws.project?.root;
    if (!root || !ws.desktop || busy || session) return;
    busy=true;
    status="";
    try {
      if(!await ws.ensureTrusted() || disposed) return;
      const name=bare?"":envName;
      const snap=name ? await ws.env.ensureSnapshot(name) : null;
      if (snap && !snap.build_ok) throw Error(snap.build_message);
      const [{Terminal},{FitAddon}]=await Promise.all([import("@xterm/xterm"),import("@xterm/addon-fit"),import("@xterm/xterm/css/xterm.css")]);
      if(disposed || ws.project?.root!==root || !ws.trusted)return;
      if(!terminal){
        terminal=new Terminal({fontFamily:'Consolas, "Microsoft YaHei UI", monospace',fontSize:13,scrollback:3000,cursorBlink:true,
          theme:palette(),minimumContrastRatio:4.5});
        fit=new FitAddon();
        terminal.loadAddon(fit);
        terminal.open(host);
        terminal.attachCustomKeyEventHandler(e=>!(e.ctrlKey && e.key==="`"));
        terminal.onData(data=>void session?.send(data).catch(error));
        terminal.onResize(({cols,rows})=>void session?.resize(cols,rows).catch(error));
        observer=new ResizeObserver(resize);
        observer.observe(host);
      }
      terminal.reset();
      resize();
      label="PowerShell · "+(name||"系统环境")+(snap?" · "+snap.id:"");
      const channel=openSession("terminal",data=>terminal?.write(data),message=>{
        status=message;session=undefined;
      });
      session=channel;
      await channel.startTerminal(root,terminal.cols,terminal.rows,snap?.id);
      if(disposed) await channel.close();
      else if(visible) terminal.focus();
    }catch(e){session=undefined;error(e);}
    finally{busy=false;}
  }
  async function stop(){
    busy=true;
    try{await session?.close();status="终端已关闭";}catch(e){error(e);}
    finally{session=undefined;busy=false;}
  }
  onDestroy(()=>{disposed=true;observer?.disconnect();terminal?.dispose();void session?.close().catch(()=>{});});
</script>
<div class={["panel", {hidden:!visible}]}>
  <div class="bar">
    <span>{session?label:(busy?"正在启动…":status||"PowerShell")}</span>
    {#if session}
      <span class="msg">{status}</span>
      <button onclick={()=>terminal?.clear()}>清屏</button>
      <button disabled={busy} onclick={stop}>结束终端</button>
    {:else if ws.project}
      <button class="start" disabled={busy} onclick={()=>start()}>启动 PowerShell{envName?" · "+envName:""}</button>
      {#if envName}<button disabled={busy} onclick={()=>start(true)}>使用系统环境</button>{/if}
    {:else}
      <button onclick={()=>void ws.openProject()}>打开工程…</button>
    {/if}
  </div>
  <div class="host" bind:this={host}></div>
</div>
<style>
  .panel{min-height:0;display:grid;grid-template-rows:auto minmax(0,1fr);background:var(--canvas)}
  .hidden{display:none}
  .bar{display:flex;overflow-x:auto;white-space:nowrap;align-items:center;padding:3px 10px;gap:10px;background:var(--panel);font-size:12px;min-height:30px}
  span{color:var(--muted);overflow-wrap:anywhere}.msg{flex:1}.start,.start:hover:not(:disabled),button:hover:not(:disabled){color:var(--accent)}
  button{white-space:nowrap;padding:3px 6px} .host{min-height:0;overflow:hidden;padding:6px 8px;}
  .host :global(.xterm){height:100%}
</style>
