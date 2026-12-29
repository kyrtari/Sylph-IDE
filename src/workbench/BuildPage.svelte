<script lang="ts">
  import { untrack } from "svelte";
  import { FolderSearch, Hammer, Play, RefreshCw, RotateCcw, Square, Trash2 } from "@lucide/svelte";
  import type { Build } from "./build.svelte";
  import type { Workspace } from "./workspace.svelte";
  import type { Environments } from "./environments.svelte";
  import type { Documents } from "./documents.svelte";
  import type { BuildAction, BuildConfig, Diagnostic } from "../services/build";

  let { build, ws, env, docs }: { build: Build; ws: Workspace; env: Environments; docs: Documents } = $props();

  let draft = $state<BuildConfig>({
    name: "",
    env: "",
    app: "",
    board: "",
    dir: "",
    runner: "",
  });
  let previousName = $state("");
  let message = $state("");
  let boardQuery = $state("");

  $effect(() => {
    void ws.project?.root;
    const current = build.current;
    untrack(() => {
      if (current) {
        draft = { ...current };
        previousName = current.name;
      } else {
        draft = { name: "", env: env.current?.name ?? "", app: "", board: "", dir: "", runner: "" };
        previousName = "";
      }
    });
  });

  const snapshot = $derived(
    draft.env === build.current?.env && build.snapshot ? build.snapshot : (env.snapshot && env.current?.name === draft.env ? env.snapshot : null),
  );
  const boardOptions = $derived(
    (snapshot?.boards ?? [])
      .filter(item => item.toLowerCase().includes(boardQuery.trim().toLowerCase()))
      .slice(0, 24),
  );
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
    if (value < 1024 * 1024) return (value / 1024).toFixed(1) + " KiB";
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
      const saved = build.saveConfig({ ...draft }, previousName || undefined);
      draft = { ...saved };
      previousName = saved.name;
      if (!silent) message = "已保存构建配置";
      return saved;
    } catch (error) {
      message = String(error);
      return null;
    }
  }

  function selectConfig(name: string) {
    message = "";
    build.select(name);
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
  <header>
    <h1><Hammer size={20} />构建配置</h1>
    <p>管理工程构建配置，核对目录缓存，运行 Build / Flash / Pristine / Clean / Stop，并查看日志诊断与产物统计。</p>
  </header>

  <section class="card">
    <div class="card-head"><h2>工程与信任</h2></div>
    {#if !ws.project}
      <p>尚未打开工程。请从欢迎页或命令面板打开本地工程目录。</p>
    {:else}
      <p class="path">{ws.project.root}</p>
      <div class="row">
        {#if ws.trusted}
          <span class="badge ok">已信任 · 允许调用手选工具</span>
          <button disabled={build.running} onclick={() => ws.revokeTrust()}>撤销信任</button>
        {:else}
          <span class="badge warn">未信任 · 仅阅读与编辑，不启动外部进程</span>
          <button class="primary" onclick={() => void ws.ensureTrusted()}>信任此工程</button>
        {/if}
      </div>
    {/if}
  </section>

  <div class="config-fields" inert={build.running}>
  <section class="card">
    <div class="card-head"><h2>环境与探测</h2></div>
    <div class="row">
      <label for="build-env-select">环境引用</label>
      <select id="build-env-select" bind:value={draft.env}>
        {#if ws.env.profiles.length === 0}<option value="">（尚未保存环境）</option>{/if}
        {#each ws.env.profiles as profile}
          <option value={profile.name}>{profile.name}{ws.env.current === profile ? " · 当前" : ""}</option>
        {/each}
      </select>
      <button disabled={build.probing || !ws.project || !draft.env} onclick={probe}>
        <RefreshCw size={14} />{build.probing ? "探测中…" : "重新探测"}
      </button>
      {#if !ws.env.profiles.length}<button onclick={() => docs.page("environment")}>配置首个环境</button>{/if}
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
      {#if Object.keys(snapshot.conflicts).length}
        <ul class="warnings">
          {#each Object.entries(snapshot.conflicts) as [key, text]}
            <li>{key}：{text}</li>
          {/each}
        </ul>
      {/if}
    {:else}
      <p>尚未探测当前环境。点击「重新探测」核对工具版本、工作区一致性与可用板卡。</p>
    {/if}
  </section>

  <section class="card">
    <div class="card-head"><h2>构建配置</h2></div>
    {#if ws.project}
      <div class="row config-row">
        <label for="build-config-select">配置</label>
        <select id="build-config-select" value={build.current?.name ?? ""}
          onchange={event => selectConfig(event.currentTarget.value)}>
          {#each build.configs as item}
            <option value={item.name}>{item.name}</option>
          {/each}
        </select>
        <button onclick={add}>新建</button>
        <button onclick={copy}>复制</button>
        <button onclick={remove}>删除</button>
      </div>
      <div class="form-grid">
        <label>配置名称
          <input aria-label="配置名称" bind:value={draft.name} placeholder="例如 ECU A" />
        </label>
        <label>环境引用
          <select aria-label="配置环境" bind:value={draft.env}>
            {#if ws.env.profiles.length === 0}<option value="">无可用环境</option>{/if}
            {#each ws.env.profiles as profile}
              <option value={profile.name}>{profile.name}</option>
            {/each}
          </select>
        </label>
        <label>应用目录
          <input aria-label="应用目录" bind:value={draft.app} placeholder="相对工程根，例如 firmware/ecu_a" />
        </label>
        <label>完整板目标
          <input aria-label="板目标" list="build-boards" bind:value={draft.board}
            placeholder="例如 nucleo_g474re 或 nucleo_g474re/stm32g474xx" />
          <datalist id="build-boards">
            {#each snapshot?.boards ?? [] as board}<option value={board}></option>{/each}
          </datalist>
        </label>
        <label>构建目录
          <input aria-label="构建目录" bind:value={draft.dir} placeholder="相对工程根，例如 build/sylph_ecu_a" />
        </label>
        <label>烧录 runner（可选）
          <input aria-label="烧录 runner" bind:value={draft.runner} placeholder="留空则按构建产物 runners.yaml" />
        </label>
      </div>
      {#if snapshot?.boards?.length}
        <div class="board-picker">
          <input aria-label="搜索板卡" placeholder="搜索 west boards 板卡（如 nucleo_g474re）" bind:value={boardQuery} />
          <span class="muted">{snapshot.boards.length} 个可用</span>
          {#if boardOptions.length}
            <div class="board-list">
              {#each boardOptions as board}
                <button type="button" class={{ selected: draft.board === board }} onclick={() => (draft.board = board)}>{board}</button>
              {/each}
            </div>
          {:else}
            <span class="muted">没有匹配的板卡，可直接手动输入完整板目标。</span>
          {/if}
        </div>
      {/if}
      <div class="row actions">
        <button onclick={() => saveOnly()}>保存配置</button>
        <button disabled={build.validating || !ws.project} onclick={validateCache}>
          <FolderSearch size={14} />{build.validating ? "校验中…" : "校验目录与缓存"}
        </button>
        <button class="primary" disabled={!canRun} onclick={() => runAction("build")}>
          <Play size={14} />Build
        </button>
        <button disabled={!canRun} title="先增量构建，再确认并烧录" onclick={() => runAction("flash")}>
          <Play size={14} />Build &amp; Flash
        </button>
        <button disabled={!canRun} onclick={() => runAction("pristine")}>
          <RotateCcw size={14} />Pristine
        </button>
        <button disabled={!canRun} onclick={() => runAction("clean")}>
          <Trash2 size={14} />Clean
        </button>

      </div>
      {#if message}<p class="message" role="status">{message}</p>{/if}
      {#if build.validation}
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
    {:else}
      <p>打开工程后可管理多套命名构建配置，按工程保存在本机，不写入工程目录。</p>
    {/if}
  </section>

  </div>
  {#if build.running && !build.programming}
    <div class="row"><button class="danger" onclick={() => void build.stop()}><Square size={14} />Stop</button></div>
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
        <dt>Flash / RAM</dt>
        <dd>{shownTask.artifacts.flash_bytes !== null ? formatBytes(shownTask.artifacts.flash_bytes) : "—"} / {shownTask.artifacts.ram_bytes !== null ? formatBytes(shownTask.artifacts.ram_bytes) : "—"}</dd>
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
      <p>{build.running ? "构建进行中，实时日志显示在底部输出面板。" : "尚无构建记录。完成配置后点击 Build 或按 Ctrl+Shift+B。"}</p>
    {/if}
  </section>


</div>

<style>
  .page { flex: 1; overflow: auto; width: 100%; max-width: 920px; margin: 0 auto; padding: 20px clamp(14px, 4vw, 36px) 34px; display: flex; flex-direction: column; gap: 14px; }
  header h1 { display: flex; align-items: center; gap: 8px; font-size: 21px; font-weight: 600; margin: 0 0 6px; }
  header p { margin: 0; color: var(--muted); font-size: 13px; }
  .card { border: 1px solid var(--line); background: var(--panel); padding: 12px 14px; display: flex; flex-direction: column; gap: 10px; }
  .card-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  h2 { font-size: 15px; margin: 0; font-weight: 600; }
  .row { display: flex; flex-wrap: wrap; gap: 7px; align-items: center; }
  .row label { margin: 0; }
  .path { margin: 0; font-family: var(--mono); font-size: 12px; color: var(--soft); overflow-wrap: anywhere; }
  button { background: var(--canvas); border: 1px solid var(--line); padding: 5px 10px; gap: 5px; min-height: 28px; }
  button:hover:not(:disabled) { background: var(--selection); }
  .primary { background: var(--accent); color: var(--on-accent); border-color: transparent; }
  .primary:hover:not(:disabled) { background: var(--accent-hover); }
  .danger { background: var(--error); color: white; border-color: transparent; }
  input, select { min-width: 0; height: 28px; padding: 3px 6px; background: var(--canvas); border: 1px solid var(--border); }
  .config-row select { min-width: 180px; flex: 1; }
  .form-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(250px, 1fr)); gap: 10px 14px; }
  .form-grid label { display: flex; flex-direction: column; gap: 4px; font-size: 12px; color: var(--soft); }
  .form-grid input, .form-grid select { width: 100%; }
  .board-picker { display: flex; flex-direction: column; gap: 6px; }
  .board-picker > input { width: min(420px, 100%); }
  .board-list { display: flex; flex-wrap: wrap; gap: 5px; max-height: 120px; overflow: auto; }
  .board-list button { font: 12px var(--mono); padding: 2px 7px; min-height: 24px; }
  .board-list button.selected { border-color: var(--accent); color: var(--accent); background: var(--selection); }
  .actions { margin-top: 2px; }
  .badge { display: inline-flex; align-items: center; padding: 2px 8px; font-size: 12px; border: 1px solid var(--line); background: var(--canvas); }
  .badge.ok, .badge.succeeded { color: var(--comment); border-color: var(--comment); }
  .badge.warn { color: var(--folder); border-color: var(--folder); }
  .badge.failed, .badge.cancelled { color: var(--error); border-color: var(--error); }
  .summary-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 6px 14px; font-size: 12px; }
  .summary-grid > div { display: grid; grid-template-columns: 56px minmax(0, 1fr); gap: 6px; align-items: start; }
  .summary-grid strong { color: var(--muted); font-weight: 500; }
  .summary-grid span { overflow-wrap: anywhere; }
  .failed { color: var(--error); }
  .tools-list { display: flex; flex-wrap: wrap; gap: 6px 14px; font-size: 12px; }
  .tools-list > div { display: flex; gap: 5px; align-items: center; }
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
  .config-fields { display: contents; }
</style>
