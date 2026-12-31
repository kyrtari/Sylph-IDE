<script lang="ts">
  import { ArrowDown, ArrowUp, Bug, Circle, Pause, Play, SkipForward, Trash2, Unplug } from "@lucide/svelte";
  import type { DebugController } from "./debug.svelte";

  let { debug }: { debug: DebugController } = $props();

  const states = {
    idle: "未连接", connecting: "连接中", running: "运行中", stopped: "已暂停", closing: "断开中"
  };
  const name = (path: string) => path.split(/[\\/]/).pop() || path;
</script>

<div class="debug-panel">
  <div class="toolbar">
    <span class="state" role="status"><Bug size={14}/> {states[debug.phase]}</span>
    {#if !debug.active}
      <form onsubmit={e => { e.preventDefault(); void debug.start(); }}>
        <span class="host">127.0.0.1:</span>
        <input type="text" inputmode="numeric" aria-label="调试端口" bind:value={debug.port}/>
        <button class="connect" type="submit" aria-label="连接调试" title="连接调试"><Play size={13}/> 连接</button>
      </form>
    {:else}
      <div class="controls" aria-label="调试控制">
        <button aria-label="继续" title="继续 (F5)" disabled={debug.phase !== "stopped" || debug.busy} onclick={() => debug.move("continue")}><Play size={15}/></button>
        <button aria-label="暂停" title="暂停 (F6)" disabled={debug.phase !== "running" || debug.busy} onclick={() => debug.move("pause")}><Pause size={15}/></button>
        <button aria-label="单步跳过" title="单步跳过 (F10)" disabled={debug.phase !== "stopped" || debug.busy} onclick={() => debug.move("next")}><SkipForward size={15}/></button>
        <button aria-label="单步进入" title="单步进入 (F11)" disabled={debug.phase !== "stopped" || debug.busy} onclick={() => debug.move("step")}><ArrowDown size={15}/></button>
        <button aria-label="跳出函数" title="跳出函数 (Shift+F11)" disabled={debug.phase !== "stopped" || debug.busy} onclick={() => debug.move("finish")}><ArrowUp size={15}/></button>
        <span class="divider"></span>
        <button aria-label="断开调试" title="断开调试 (Shift+F5)" disabled={debug.phase === "closing"} onclick={() => void debug.stop()}><Unplug size={15}/></button>
      </div>
    {/if}
    {#if debug.message && debug.phase !== "idle"}
      <span class="message" role="status" title={debug.message}>{debug.message}</span>
    {/if}
  </div>
  {#if debug.message && debug.phase === "idle"}
    <div class={["notice",{error:debug.message !== "已断开调试连接"}]} role="status">{debug.message}</div>
  {/if}
  {#if !debug.active}
    <p class="hint">请手动启动 GDB Server，确保已烧录固件与当前 ELF 一致。编辑器中按 F9 切换断点。</p>
  {/if}
  <div class={["details",{idle:!debug.active}]}>
    <section>
      <h3>断点 <span>{debug.points.length}</span></h3>
      <div class="items">
        {#each debug.points as point (point.path + ":" + point.line)}
          <div class="row">
            <span class={["point",{bound:!!point.number}]} title={point.number ? "已绑定" : "未绑定"}><Circle size={11} fill={point.number ? "currentColor" : "none"}/></span>
            <button class="location" disabled={!debug.canJump(point)} title={point.path + ":" + point.line + (point.number ? " · 已绑定" : " · 未绑定")} onclick={() => debug.jump(point)}>{name(point.path)}:{point.line}</button>
            <span class="binding">{point.number ? "已绑定" : "未绑定"}</span>
            <button class="remove" aria-label="删除断点" title="删除断点" disabled={debug.busy || (debug.active && debug.phase !== "stopped")} onclick={() => debug.remove(point)}><Trash2 size={13}/></button>
          </div>
        {:else}
          <span class="empty">暂无断点</span>
        {/each}
      </div>
    </section>
    {#if debug.active}
      <section>
        <h3>调用栈 <span>{debug.frames.length}</span></h3>
        <div class="items">
          {#each debug.frames as frame (frame.level)}
            <button class="frame" disabled={!debug.canJump(frame)} title={frame.path + ":" + frame.line} onclick={() => debug.jump(frame)}>
              <span class="level">#{frame.level}</span> {frame.func} <span class="source">{frame.path ? name(frame.path) + ":" + frame.line : frame.address}</span>
            </button>
          {:else}
            <span class="empty">暂停后显示调用栈</span>
          {/each}
        </div>
      </section>
      <section>
        <h3>寄存器 <span>{debug.registers.length}</span></h3>
        <div class="items registers">
          {#each debug.registers as register}
            <div class="register"><span>{register.name}</span><code title={register.value}>{register.value}</code></div>
          {:else}
            <span class="empty">暂停后显示寄存器</span>
          {/each}
        </div>
      </section>
    {/if}
  </div>
</div>

<style>
  .debug-panel { min-width:0; min-height:0; height:100%; display:flex; flex-direction:column; container-type:inline-size; background:var(--panel); font-size:12px; }
  .toolbar { display:flex; align-items:center; gap:10px; padding:4px 10px; min-height:32px; flex:none; border-bottom:1px solid var(--line); overflow-x:auto; white-space:nowrap; }
  .state, form, .controls, .connect { display:flex; align-items:center; gap:5px; }
  .state { color:var(--muted); flex:none; }
  .host, .hint, .empty, .binding, h3 span, .level, .source { color:var(--muted); }
  form { gap:4px; }
  input { width:52px; min-width:0; background:var(--canvas); color:var(--text); border:1px solid var(--line); border-radius:var(--radius-sm); padding:3px 5px; font:inherit; }
  button { padding:3px 5px; display:inline-flex; align-items:center; gap:5px; }
  button:not(:disabled):hover, .connect { color:var(--accent); }
  .connect { border:1px solid var(--line); background:var(--canvas); }
  .controls { gap:2px; }
  .divider { height:16px; border-left:1px solid var(--line); margin:0 3px; }
  .message { overflow:hidden; text-overflow:ellipsis; color:var(--muted); }
  .notice { color:var(--muted); padding:4px 10px; max-height:64px; overflow:auto; overflow-wrap:anywhere; flex:none; }
  .notice.error { color:var(--error); }
  .hint { margin:0; padding:5px 10px; line-height:1.45; flex:none; }
  .details { flex:1; min-height:0; display:grid; grid-template-columns:minmax(0,1fr) minmax(0,1fr) minmax(0,1fr); }
  .details.idle { grid-template-columns:minmax(0,1fr); }
  section { min-height:0; min-width:0; display:flex; flex-direction:column; border-right:1px solid var(--line); }
  section:last-child { border-right:0; }
  h3 { margin:0; padding:5px 9px; font-size:12px; font-weight:600; border-bottom:1px solid var(--line); flex:none; }
  h3 span { font-weight:400; margin-left:3px; }
  .items { overflow:auto; min-height:0; padding:3px 6px; }
  .row, .register { display:flex; align-items:center; gap:5px; min-width:0; }
  .point { color:var(--muted); display:flex; flex:none; }
  .point.bound { color:var(--error); }
  .location, .frame { text-align:left; min-width:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .location { padding:3px 2px; }
  .binding { font-size:11px; flex:none; }
  .remove { margin-left:auto; flex:none; }
  .frame { display:block; width:100%; }
  .register { justify-content:space-between; padding:3px 2px; }
  .register code { font-family:var(--mono); user-select:text; overflow-wrap:anywhere; }
  .empty { display:block; padding:3px; }
  @container (max-width:550px) {
    .details:not(.idle) { display:flex; flex-direction:column; overflow:auto; }
    .details:not(.idle) section { flex:none; max-height:135px; border-right:0; border-bottom:1px solid var(--line); }
    .toolbar { gap:6px; padding-inline:6px; }
    .hint { padding-inline:6px; }
    .binding { display:none; }
  }
</style>
