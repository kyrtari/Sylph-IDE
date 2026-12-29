<script lang="ts">
  import { CircleCheck, Copy, FolderSearch, Plus, RefreshCw, RotateCcw, Save, Trash2 } from "@lucide/svelte";
  import type { Build } from "./build.svelte";
  import type { Workspace } from "./workspace.svelte";
  import type { Environments } from "./environments.svelte";
  import type { Documents } from "./documents.svelte";
  import type { BuildAction, Diagnostic } from "../services/build";

  let { build, ws, env, docs }: { build: Build; ws: Workspace; env: Environments; docs: Documents } = $props();

  const draft = $derived(build.draft);
  let message = $state("");
  let boardQuery = $state("");
  let boardPicker = $state(false);
  let boardTarget = $state<HTMLInputElement>();

  export function focusBoard() {
    if (!boardTarget) return;
    boardTarget.focus();
    boardTarget.select();
    boardPicker = !!snapshot?.boards.length;
  }

  const snapshot = $derived(
    draft.env === build.current?.env && build.snapshot ? build.snapshot : (env.snapshot && env.current?.name === draft.env ? env.snapshot : null),
  );
  const boardOptions = $derived((snapshot?.boards ?? [])
    .filter(board => board.toLowerCase().includes(boardQuery.trim().toLowerCase())).slice(0, 24));
  const canRun = $derived(
    !!ws.project &&
      !build.running &&
      !!draft.name.trim() &&
      !!draft.board.trim() &&
      !!draft.app.trim() &&
      !!draft.dir.trim(),
  );
  const shownTask = $derived(build.task);

  function formatBytes(value: number) {
    if (value < 1024) return value + " B";
    if (value < 1024 * 1024) return (value / 1024).toFixed(2) + " KiB";
    return (value / (1024 * 1024)).toFixed(2) + " MiB";
  }

  function actionLabel(action: BuildAction) {
    if (action === "flash") return "构建并核验";
    if (action === "program") return "烧录";
    if (action === "pristine") return "Pristine 构建";
    if (action === "clean") return "清理";
    return "构建";
  }

  function statusLabel(status: string) {
    if (status === "succeeded") return "成功";
    if (status === "cancelled") return "已取消";
    return "失败";
  }

  function saveOnly(silent = false) {
    try {
      const saved = build.saveConfig({ ...draft });
      if (!silent) message = "已保存构建配置";
      return saved;
    } catch (error) {
      message = String(error);
      return null;
    }
  }

  function add() {
    try {
      const next = build.addConfig();
      message = `已新建配置 · ${next.name}`;
    } catch (error) {
      message = String(error);
    }
  }

  function copy() {
    try {
      const next = build.copyConfig();
      message = next ? `已复制配置 · ${next.name}` : "";
    } catch (error) {
      message = String(error);
    }
  }

  function remove() {
    try {
      build.removeConfig();
      message = "已删除配置（不会删除已有构建目录或文件）";
    } catch (error) {
      message = String(error);
    }
  }

  async function probe() {
    message = "";
    if (!saveOnly(true)) return;
    try {
      const result = await build.probe();
      if (result) message = "环境探测完成 · " + result.id;
    } catch (error) {
      message = String(error);
    }
  }

  async function validateCache() {
    message = "";
    if (!saveOnly(true)) return;
    try {
      const result = await build.validate();
      if (result) {
        message = result.ok ? "目录与缓存校验通过" : "目录或缓存校验未通过，请修正后再构建";
      }
    } catch (error) {
      message = String(error);
    }
  }

  function runAction(action: BuildAction) {
    if (!ws.project) {
      message = "请先打开本地工程";
      return;
    }
    if (!saveOnly(true)) return;
    message = "";
    void build.run(action);
  }

  function jumpTo(diag: Diagnostic) {
    if (diag.scope && diag.relative) {
      void ws.open(diag.scope, diag.relative, true, diag.line);
    }
  }
</script>

<div class="page">
  <header class="row">
    <h1>构建配置</h1>
    {#if ws.project}
      <div class="row manage">
        <button title="新建配置" disabled={build.running || build.edited} onclick={add}><Plus size={15}/>新建</button>
        <button title="复制配置" disabled={build.running || build.edited} onclick={copy}><Copy size={15}/>复制</button>
        <button title="删除配置" disabled={build.running || build.edited || build.configs.length < 2} onclick={remove}><Trash2 size={15}/>删除</button>
      </div>
    {/if}
  </header>
  {#if !ws.project}
    <p>请从欢迎页打开本地工程，再配置构建目标。</p>
  {:else}
    <section class="card" inert={build.running}>
      <div class="row overview">
        {#if snapshot}
          <span class={{failed: !snapshot.build_ok}} title={snapshot.build_message}>
            {#if snapshot.build_ok}<CircleCheck size={15} color="var(--teal)" />{/if}
            {snapshot.build_ok ? "环境可构建" : snapshot.build_message}
          </span>
          <span class={{failed: !snapshot.flash_ok}}>{snapshot.flash_message}</span>
          <span>{snapshot.boards.length} 个板目标</span>
        {:else}
          <span>{ws.trusted ? "尚未探测环境" : "未信任工程，暂不执行工具"}</span>
        {/if}
        {#if !ws.trusted}
          <button onclick={() => void ws.ensureTrusted()}>信任此工程</button>
        {/if}
        {#if !ws.env.profiles.length}
          <button onclick={() => docs.page("environment")}>配置首个环境</button>
        {:else}
          <button class="probe" disabled={build.probing || !draft.env} onclick={probe}>
            <RefreshCw size={14} />{build.probing ? "探测中…" : "重新探测"}
          </button>
        {/if}
      </div>
      {#if snapshot && Object.keys(snapshot.conflicts).length}
        <ul class="warnings">
          {#each Object.entries(snapshot.conflicts) as [key, text]}
            <li>{key}：{text}</li>
          {/each}
        </ul>
      {/if}
      <div class="form-grid" oninput={() => message = ""}>
        <label>配置名称
          <input aria-label="配置名称" bind:value={draft.name} placeholder="例如 ECU A" />
        </label>
        <label>Zephyr 环境
          <select aria-label="配置环境" bind:value={draft.env}>
            {#if !ws.env.profiles.some(p => p.name === draft.env)}
              <option value={draft.env}>{draft.env ? draft.env + "（不可用）" : "请选择环境"}</option>
            {/if}
            {#each ws.env.profiles as profile}
              <option value={profile.name}>{profile.name}</option>
            {/each}
          </select>
        </label>
        <label>应用目录
          <input aria-label="应用目录" bind:value={draft.app} placeholder="相对工程根，例如 firmware/ecu_a" />
        </label>
        <label>构建目录
          <input aria-label="构建目录" bind:value={draft.dir} placeholder="相对工程根，例如 build/sylph_ecu_a" />
        </label>
        <div class="board-field">
          <label for="board-target">完整板目标</label>
          <div class="row">
            <input id="board-target" bind:this={boardTarget} aria-label="板目标" bind:value={draft.board} placeholder="例如 nucleo_g474re" />
            {#if snapshot?.boards.length}
              <button aria-expanded={boardPicker} title="搜索板卡" onclick={() => boardPicker = !boardPicker}>
                <FolderSearch size={16}/>
              </button>
            {/if}
          </div>
        </div>
        <label>烧录 runner（可选）
          <input aria-label="烧录 runner" bind:value={draft.runner} placeholder="留空则按构建产物 runners.yaml" />
        </label>
      </div>
      {#if boardPicker && snapshot?.boards.length}
        <div class="board-picker">
          <input aria-label="搜索板卡" placeholder="筛选板卡，或在板目标中直接填写完整名称" bind:value={boardQuery}/>
          <div class="row">
            {#each boardOptions as board}
              <button onclick={() => { draft.board = board; boardPicker = false; boardQuery = ""; message = ""; }}>{board}</button>
            {:else}
              <span class="muted">没有匹配的板卡，可手填完整板目标。</span>
            {/each}
          </div>
        </div>
      {/if}
      <div class="row actions">
        <button class="primary" onclick={() => saveOnly()}><Save size={14}/>保存配置</button>
        {#if build.edited}
          <button onclick={() => { build.resetDraft(); message = ""; }}>还原改动</button>
        {/if}
        <button disabled={build.validating} onclick={validateCache}>
          <FolderSearch size={14} />{build.validating ? "校验中…" : "校验目录与缓存"}
        </button>
        <button class="pristine" disabled={!canRun} onclick={() => runAction("pristine")}>
          <RotateCcw size={14} />Pristine
        </button>
        <button disabled={!canRun} onclick={() => runAction("clean")}>
          <Trash2 size={14} />Clean
        </button>
      </div>
      {#if build.edited}<p class="message">配置有改动，保存后可在顶部构建或烧录。</p>{/if}
      {#if message}<p class="message" role="status">{message}</p>{/if}
      {#if build.validation && !build.edited}
        <div class={["validation", { failed: !build.validation.ok }]}>
          <strong>目录校验：{build.validation.ok ? "通过" : "存在阻断"}</strong>
          <span>{build.validation.dir}
            {build.validation.exists ? (build.validation.empty ? "（空目录）" : "（已有缓存）") : "（尚未创建）"}
          </span>
          {#if build.validation.messages.length}
            <ul class="warnings">
              {#each build.validation.messages as item}<li>{item}</li>{/each}
            </ul>
          {/if}
          {#if build.validation.cache_path}<small>缓存：{build.validation.cache_path}</small>{/if}
        </div>
      {/if}
    </section>
    <details class="environment">
      <summary>工程与探测详情 · {ws.trusted ? "已信任" : "未信任"}</summary>
      <div class="row">
        <p class="path">{ws.project.root}</p>
        {#if ws.trusted}
          <button disabled={build.running} onclick={() => ws.revokeTrust()}>撤销信任</button>
        {/if}
      </div>
      {#if snapshot}
      <div class="summary-grid">
        <div><strong>构建</strong><span class={{ failed: !snapshot.build_ok }}>{snapshot.build_message}</span></div>
        <div><strong>烧录</strong><span class={{ failed: !snapshot.flash_ok }}>{snapshot.flash_message}</span></div>
        <div><strong>工作区</strong><span>{snapshot.workspace.message}</span></div>
        <div><strong>west</strong><span>{snapshot.west.message}</span></div>
        <div><strong>板卡</strong><span>{snapshot.boards.length ? snapshot.boards.length + " 个可用" : "未获取到板卡列表"}</span></div>
        <div><strong>快照</strong><span>{snapshot.id} · {new Date(snapshot.created_at * 1000).toLocaleTimeString()}</span></div>
      </div>
      {#if Object.keys(snapshot.tools).length}
        <div class="tools-list">
          {#each Object.entries(snapshot.tools) as [key, info]}
            <div title={info.path}><span>{key}</span><code>{info.version ?? "版本未知"}</code></div>
          {/each}
        </div>
      {/if}
      {/if}
    </details>
  {/if}
  <section class="card">
    <div class="card-head">
      <h2>最新任务</h2>
      {#if build.running}
        <span class="badge warn">运行中 · {build.currentAction ? actionLabel(build.currentAction) : "任务"}</span>
      {:else if build.task?.action === "program" && build.task.status === "succeeded"}
        <span class="badge ok">烧录成功，待串口验证</span>
      {:else if build.task?.status === "succeeded" && build.task.action !== "clean" && !build.task.artifacts_ok}
        <span class="badge warn">已编译 · 产物核验未通过</span>
      {:else if build.task}
        <span class="badge {build.task.status}">{statusLabel(build.task.status)}</span>
      {/if}
    </div>
    {#if build.failure}<p class="failed" role="status">{build.failure}</p>{/if}
    {#if shownTask}
      <div class="metrics">
        <span>{shownTask.config.name} · {shownTask.config.board}</span>
        {#if shownTask.artifacts.flash_bytes !== null}<span>Flash　{formatBytes(shownTask.artifacts.flash_bytes)}</span>{/if}
        {#if shownTask.artifacts.ram_bytes !== null}<span>RAM　{formatBytes(shownTask.artifacts.ram_bytes)}</span>{/if}
      </div>
      <dl class="result">
        <dt>任务</dt>
        <dd>{shownTask.task_id} · {actionLabel(shownTask.action)} · 退出码 {shownTask.exit_code ?? "无"}{shownTask.status === "cancelled" ? " · 已取消" : ""}</dd>
        <dt>命令</dt>
        <dd class="code">"{shownTask.exe}" {shownTask.args.map(arg => `"${arg}"`).join(" ")}</dd>
        <dt>工作目录</dt>
        <dd class="code">{shownTask.cwd}</dd>
        {#if build.compileLog}<dt>编译日志</dt><dd class="code">{build.compileLog}</dd>{/if}
        <dt>日志</dt>
        <dd>
          {shownTask.lines_total} 行 · {shownTask.evidence_complete ? "落盘完整" : "证据不完整"}
          {shownTask.log_path ? " · " + shownTask.log_path : " · 未落盘"}
          <button onclick={() => void build.readFullLog()}>查看落盘日志</button>
        </dd>
        <dt>产物核对</dt>
        <dd>{shownTask.action === "clean" ? "清理任务无需核验" : shownTask.artifacts_ok ? "ELF 与 HEX 已核对" : "未通过完整产物核对"}{shownTask.flash_ready && ws.trusted && build.current && JSON.stringify(draft) === JSON.stringify(build.current) ? " · 构建核验通过" : ""}</dd>
        <dt>Runner</dt>
        <dd>配置：{shownTask.config.runner || "（自动）"} · 构建产物：{shownTask.artifacts.runner ?? "未知"}</dd>

        {#if shownTask.artifacts.elf}<dt>ELF</dt><dd class="code">{shownTask.artifacts.elf.path} · {shownTask.artifacts.elf.bytes} 字节 · sha256 {shownTask.artifacts.elf.sha256}</dd>{/if}
        {#if shownTask.artifacts.hex}<dt>HEX</dt><dd class="code">{shownTask.artifacts.hex.path} · {shownTask.artifacts.hex.bytes} 字节 · sha256 {shownTask.artifacts.hex.sha256}</dd>{/if}
      </dl>
      {#if shownTask.warnings.length}
        <ul class="warnings">
          {#each shownTask.warnings as warning}<li>{warning}</li>{/each}
        </ul>
      {/if}
      {#if shownTask.artifacts.sections.length}
        <details class="sections">
          <summary>ELF 段占用（{shownTask.artifacts.sections.length} 个已分配段）</summary>
          <table>
            <thead><tr><th>段</th><th>大小</th><th>归类</th></tr></thead>
            <tbody>
              {#each shownTask.artifacts.sections as section}
                <tr>
                  <td class="code">{section.name || "（未命名）"}</td>
                  <td>{section.size} ({formatBytes(section.size)})</td>
                  <td>{section.kind}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </details>
      {/if}
      {#if shownTask.diagnostics.length}
        <div class="diagnostics">
          <h3>诊断（{shownTask.diagnostics.length}）</h3>
          {#each shownTask.diagnostics as diag}
            <button class={["diag-row", diag.severity]} disabled={!diag.scope || !diag.relative}
              onclick={() => jumpTo(diag)} title={diag.scope && diag.relative ? "点击跳转到对应文件行" : "无法映射到工程或源码目录"}>
              {diag.raw_path}:{diag.line}{diag.column ? ":" + diag.column : ""} · {diag.severity}: {diag.message}
            </button>
          {/each}
        </div>
      {/if}
    {:else}
      <p>{build.running ? "构建进行中，实时日志显示在输出面板。" : "尚无构建记录。完成配置后点击顶部「构建」或按 Ctrl+Shift+B。"}</p>
    {/if}
  </section>


</div>

<style>
  .page { flex: 1; overflow: auto; width: 100%; max-width: 900px; margin: 0 auto; padding: 20px clamp(14px, 4vw, 36px) 34px; display: flex; flex-direction: column; gap: 14px; }
  header h1 { font-size:21px; margin:0; font-weight:600; }
  .card { display:flex; flex-direction:column; gap:12px; }
  .manage, .probe, .pristine { margin-left:auto; }
  .manage button, .probe, .pristine, .pristine + button { border-color:transparent; }
  .overview { border-block:1px solid var(--line); padding:9px 0; color:var(--muted); }
  .overview span { display:flex; gap:6px; align-items:center; padding-right:8px; }
  .probe { color:var(--accent); }
  .metrics { display:flex; flex-wrap:wrap; gap:8px 24px; font:13px var(--mono); color:var(--teal); }
  .environment { border-block:1px solid var(--line); padding:10px 0; color:var(--muted); }
  .environment summary { cursor:pointer; }
  .environment > div { margin-top:10px; }
  .card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  h2 { font-size: 15px; margin: 0; font-weight: 600; }
  .row { display: flex; flex-wrap: wrap; gap: 7px; align-items: center; }
  .path { margin: 0; font-family: var(--mono); font-size: 12px; color: var(--soft); overflow-wrap: anywhere; }
  button { background: var(--canvas); border: 1px solid var(--border); padding: 5px 10px; gap: 5px; min-height: 28px; }
  button:hover:not(:disabled) { background: var(--selection); }
  .primary { background: var(--accent); color: var(--on-accent); border-color: transparent; }
  .primary:hover:not(:disabled) { background: var(--accent-hover); }
  input, select { min-width:0; height:34px; padding:4px 9px; font:14px var(--mono); color:var(--text); }
  .form-grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(265px,100%),1fr)); gap:16px 24px; margin:7px 0; }
  .form-grid label, .board-field { display:flex; flex-direction:column; gap:6px; color:var(--soft); }
  .form-grid input,.form-grid select { width:100%; }
  .board-field .row { flex-wrap:nowrap; gap:4px; }
  .board-field button { height:34px; }
  .board-picker input { width:100%; }
  .board-picker .row { margin-top:6px; max-height:112px; overflow:auto; }
  .board-picker button { font:12px var(--mono); white-space:normal; overflow-wrap:anywhere; }
  .actions { margin-top:4px; }
  .badge { display: inline-flex; align-items: center; padding: 2px 8px; font-size: 12px; border: 1px solid var(--line); background: var(--canvas); }
  .badge.ok, .badge.succeeded { color: var(--comment); border-color: var(--comment); }
  .badge.warn { color: var(--folder); border-color: var(--folder); }
  .badge.failed, .badge.cancelled { color: var(--error); border-color: var(--error); }
  .summary-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(240px,100%), 1fr)); gap: 6px 14px; font-size: 12px; }
  .summary-grid > div { display: grid; grid-template-columns: 56px minmax(0, 1fr); gap: 6px; align-items: start; }
  .summary-grid strong { color: var(--muted); font-weight: 500; }
  .summary-grid span { overflow-wrap: anywhere; }
  .failed { color: var(--error); }
  .tools-list { display: flex; flex-wrap: wrap; gap: 6px 14px; font-size: 12px; }
  .tools-list > div { overflow-wrap:anywhere; display: flex; gap: 5px; align-items: center; }
  .tools-list span { color: var(--muted); }
  .tools-list code { font-family: var(--mono); color: var(--soft); }
  .warnings { margin: 2px 0 0; padding-left: 18px; color: var(--error); font-size: 12px; line-height: 1.6; overflow-wrap: anywhere; }
  .message { margin: 0; font-size: 12px; color: var(--soft); overflow-wrap: anywhere; }
  .validation { border: 1px solid var(--line); background: var(--canvas); padding: 8px 10px; font-size: 12px; display: flex; flex-direction: column; gap: 4px; }
  .validation small { color: var(--muted); font-family: var(--mono); overflow-wrap: anywhere; }
  .result { display: grid; grid-template-columns: 82px minmax(0, 1fr); gap: 6px 10px; margin: 0; font-size: 12px; }
  .result dt { color: var(--muted); }
  .result dd { margin: 0; overflow-wrap: anywhere; user-select: text; }
  .code { font-family: var(--mono); }
  .sections summary { cursor: pointer; font-size: 12px; color: var(--soft); }
  .sections table { width: 100%; border-collapse: collapse; margin-top: 8px; font-size: 12px; }
  .sections th, .sections td { text-align: left; padding: 3px 6px; border-bottom: 1px solid var(--line); }
  .diagnostics { display: flex; flex-direction: column; gap: 4px; }
  .diagnostics h3 { font-size: 13px; margin: 4px 0 2px; }
  .diag-row { text-align: left; width: 100%; white-space: normal; overflow-wrap: anywhere; font-family: var(--mono); font-size: 12px; border-color: transparent; background: var(--canvas); }
  .diag-row.error { color: var(--error); }
  .diag-row.warning { color: var(--folder); }
</style>
