<script lang="ts" module>
  export type Entry = { time: string; message: string; error: boolean };
</script>

<script lang="ts">
  import { tick } from "svelte";
  import type { Layout } from "./layout.svelte";
  import TerminalPanel from "./TerminalPanel.svelte";
  import SerialPanel from "./SerialPanel.svelte";
  import { RefreshCw, ScrollText, Trash2, X } from "@lucide/svelte";
  import type { Workspace } from "./workspace.svelte";
  import type { Diagnostic } from "../services/build";

  let { entries, pending, refresh, clear, close, ws, layout }: {
    layout: Layout;
    entries: Entry[];
    pending: boolean;
    refresh: () => void;
    clear: () => void;
    close: () => void;
    ws: Workspace;
  } = $props();

  let tab = $derived(layout.panel);
  let log = $state<HTMLDivElement>();
  let buildLog = $state<HTMLDivElement>();

  $effect(() => {
    if (ws.build.running) layout.openPanel("build");
  });

  $effect(() => {
    if (entries.length && tab === "workbench") {
      void tick().then(() => log?.scrollTo(0, log.scrollHeight));
    }
  });

  const visibleBuildLines = $derived(ws.build.logs.slice(-500));

  $effect(() => {
    if (visibleBuildLines.length && tab === "build") {
      void tick().then(() => buildLog?.scrollTo(0, buildLog.scrollHeight));
    }
  });

  function openDiag(diag: Diagnostic) {
    if (diag.scope && diag.relative) void ws.open(diag.scope, diag.relative, true, diag.line);
  }

  function clearCurrent() {
    if (tab === "build") ws.build.clearLogs();
    else clear();
  }

  function statusText() {
    if (ws.build.programming) return "烧录中";
    if (ws.build.running) return "运行中";
    if (ws.build.failure) return "已停止";
    if (ws.build.task?.action==="program" && ws.build.task.status==="succeeded") return "烧录成功，待串口验证";
    if (ws.build.task) {
      if (ws.build.task.status === "succeeded") return ws.build.task.action !== "clean" && !ws.build.task.artifacts_ok ? "产物核验未通过" : "成功";
      if (ws.build.task.status === "cancelled") return "已取消";
      return "失败";
    }
    return "";
  }
</script>

<section aria-label="输出面板" class={{collapsed:!layout.output}}>
  <header>
    <strong>输出</strong>
    <div class="tabs" role="tablist">
      <button role="tab" aria-selected={tab === "workbench"} onclick={() => layout.openPanel("workbench")}>工作台</button>
      <button role="tab" aria-selected={tab === "build"} onclick={() => layout.openPanel("build")}>
        构建日志{statusText() ? " · " + statusText() : ""}
      </button>
      {#if ws.desktop}
        <button role="tab" aria-selected={tab==="terminal"} onclick={()=>layout.openPanel("terminal")}>终端</button>
        <button role="tab" aria-selected={tab==="serial"} onclick={()=>layout.openPanel("serial")}>串口</button>
      {/if}
    </div>
    <div class="tools">
      {#if tab==="build" || tab==="workbench"}
      {#if tab === "build"}
        {#if ws.build.task}
          <button title="查看落盘日志" aria-label="查看落盘日志" onclick={() => void ws.build.readFullLog()}><ScrollText size={14} /></button>
        {/if}
      {:else}
        <button title="重新读取 Rust 版本" disabled={pending} onclick={refresh}><RefreshCw /></button>
      {/if}
      <button title={tab === "build" ? "清空构建日志" : "清空输出"}
        disabled={tab === "build" ? !ws.build.logs.length : !entries.length} onclick={clearCurrent}><Trash2 /></button>
      {/if}
      <button title="关闭输出面板 (Ctrl+J)" onclick={close}><X /></button>
    </div>
  </header>
  {#if tab === "workbench"}
    <div class="log" bind:this={log} role="log" aria-label="工作台消息">
      {#each entries as entry}
        <div class={["line", { error: entry.error }]}>
          <time>{entry.time}</time>
          <span>{entry.message}</span>
        </div>
      {:else}
        <span class="muted">暂无输出</span>
      {/each}
    </div>
  {:else if tab==="build"}
    <div class="log build-log" bind:this={buildLog} role="log" aria-label="构建日志">
      {#if ws.build.failure}<div class="error">{ws.build.failure}</div>{/if}
      {#if ws.build.logs.length}
        {#if ws.build.totalLines > visibleBuildLines.length}
          <div class="muted note">仅显示最近 {visibleBuildLines.length} / 共 {ws.build.totalLines} 行；结束后可查看落盘日志。</div>
        {/if}
        {#each visibleBuildLines as line (line.seq)}
          <div class={["line", { error: line.stream === "stderr" || line.diag?.severity === "error", warn: line.diag?.severity === "warning" }]}>
            <time>{line.seq}</time>
            {#if line.diag}
              <button class="line-button" disabled={!line.diag.scope || !line.diag.relative}
                onclick={() => openDiag(line.diag!)}
                title={line.diag.scope && line.diag.relative ? "点击跳转到对应文件行" : "无法映射到工程或源码目录"}>
                <span class="stream">{line.stream}</span>{line.text}
              </button>
            {:else}
              <span class="text"><span class="stream">{line.stream}</span>{line.text}</span>
            {/if}
          </div>
        {/each}
      {:else if ws.build.failure}
        <!-- Failure is displayed above the output. -->
      {:else if ws.build.running}
        <span class="muted">正在启动构建并等待输出…</span>
      {:else}
        <span class="muted">暂无构建日志</span>
      {/if}
    </div>
  {/if}

  {#if ws.desktop}
    {#key ws.project?.root}
      <TerminalPanel {ws} visible={tab==="terminal" && layout.output}/>
      <SerialPanel visible={tab==="serial" && layout.output}/>
    {/key}
  {/if}
</section>

<style>
  .collapsed {display:none}
  section { grid-area: 3/1; display: grid; grid-template-rows: 31px minmax(0, 1fr); min-height: 0; border-top: 1px solid var(--line); position: relative; }
  header { overflow-x:auto; white-space:nowrap;display: flex; gap: 14px; align-items: center; padding: 0 3px 0 15px; border-bottom: 1px solid var(--line); color: var(--muted); font-size: 12px; }
  strong { line-height: 28px; color: var(--text); border-bottom: 2px solid var(--accent); font-weight: 500; }
  .tabs { display: flex; align-self: stretch; gap: 4px; }
  .tabs button { height: 100%; padding: 0 9px; color: var(--muted); border-bottom: 2px solid transparent; }
  .tabs button[aria-selected="true"] { color: var(--text); border-bottom-color: var(--accent); }
  .log { overflow: auto; padding: 7px 15px; font: 13px/1.6 var(--mono); user-select: text; }
  .line { display: flex; gap: 16px; overflow-wrap: anywhere; }
  .line time { color: var(--muted); flex: none; min-width: 26px; text-align: right; }
  .line.error { color: var(--error); }
  .line.warn { color: var(--folder); }
  .text { white-space: pre-wrap; }
  .stream { display: inline-block; min-width: 48px; margin-right: 8px; color: var(--muted); font-size: 11px; text-transform: uppercase; }
  .line-button { display: flex; align-items: flex-start; text-align: left; gap: 0; width: 100%; white-space: pre-wrap; overflow-wrap: anywhere; font: inherit; background: transparent; padding: 0; }
  .line-button:hover:not(:disabled) { background: var(--hover); color: var(--accent); }
  .note { margin-bottom: 4px; font-size: 12px; }
</style>
