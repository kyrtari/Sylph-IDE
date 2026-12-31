<script lang="ts">
  import { ChevronDown, ChevronRight, CircleAlert, CircleCheck, Copy, FolderSearch, Info, Pencil, Plus, RefreshCw, RotateCcw, Save, Trash2 } from "@lucide/svelte";
  import type { Build } from "./build.svelte";
  import type { Workspace } from "./workspace.svelte";
  import type { Environments } from "./environments.svelte";
  import type { Documents } from "./documents.svelte";
  import type { BuildAction, Diagnostic } from "../services/build";
  import "./pages.css";

  let { build, ws, env, docs }: { build: Build; ws: Workspace; env: Environments; docs: Documents } = $props();

  const draft = $derived(build.draft);
  let message = $state("");
  let boardQuery = $state("");
  let boardPicker = $state(false);
  let boardTarget = $state<HTMLInputElement>();
  let detailsOpen = $state(false);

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
  const projectName = $derived(
    ws.project ? (ws.project.root.replace(/[\\/]+$/, "").split(/[\\/]/).pop() || ws.project.root) : "",
  );
  const canSwitch = $derived(!build.running && !build.edited);
  const taskParams = $derived.by(() => {
    const config = shownTask?.config;
    if (!config) return null;
    const conf = (config.extra_conf ?? "").split(/[\r\n;]+/).map(item => item.trim()).filter(Boolean);
    const overlay = (config.dtc_overlay ?? "").split(/[\r\n;]+/).map(item => item.trim()).filter(Boolean);
    const args = (config.extra_args ?? "").split(/\s+/).filter(Boolean);
    return conf.length || overlay.length || args.length ? { conf, overlay, args } : null;
  });
  const taskTag = $derived.by(() => {
    if (build.running) return { text: "运行中", tone: "warn" };
    const task = build.task;
    if (!task) return null;
    if (task.action === "program" && task.status === "succeeded") return { text: "烧录成功", tone: "ok" };
    if (task.status === "succeeded" && task.action !== "clean" && !task.artifacts_ok) return { text: "产物核验未通过", tone: "warn" };
    if (task.status === "succeeded") return { text: "上次任务成功", tone: "ok" };
    if (task.status === "cancelled") return { text: "上次任务已取消", tone: "warn" };
    return { text: "上次任务失败", tone: "bad" };
  });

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

<div class="pg-split">
  <aside class="pg-rail">
    <div class="pg-rail-head">
      <div>
        <div class="pg-cap" title={ws.project?.root}>{ws.project ? projectName : "尚未打开工程"}</div>
        <h1>构建配置</h1>
      </div>
    </div>
    {#if ws.project}
      <div class="pg-list">
        {#each build.configs as config (config.name)}
          {const current = $derived(build.current?.name === config.name)}
          <button type="button" class={["pg-item", { "pg-on": draft.name === config.name }]}
            disabled={!canSwitch}
            onclick={() => { build.select(config.name); message = ""; }}>
            <span class="pg-led {current ? (build.edited ? "warn" : "ok") : "idle"}"></span>
            <span class="pg-item-text">
              <strong>{config.name}</strong>
              <small>{config.board || "未填板目标"} · {config.env || "未选环境"}</small>
            </span>
          </button>
        {/each}
        <button type="button" class="pg-item pg-new" title="新建配置"
          disabled={build.running || build.edited} onclick={add}>
          <span class="pg-add-icon"><Plus size={13} /></span>
          <span class="pg-item-text"><strong>新建配置</strong></span>
        </button>
      </div>
      <div class="pg-rail-foot">
        <div class="pg-rail-actions">
          <button type="button" class="pg-btn sm" title="复制配置" disabled={build.running || build.edited} onclick={copy}><Copy size={14} />复制</button>
          <button type="button" class="pg-btn sm" title="删除配置" disabled={build.running || build.edited || build.configs.length < 2} onclick={remove}><Trash2 size={14} />删除</button>
        </div>
      </div>
    {/if}
  </aside>
  <div class="pg-pane">
    {#if ws.project}
      <div class="pg-head">
        <div class="pg-head-row">
          <label class="pg-title-name">
            <span class="pg-title-auto">
              <span aria-hidden="true">{draft.name || "配置名称"}</span>
              <input aria-label="配置名称" bind:value={draft.name} placeholder="配置名称" oninput={() => message = ""} />
            </span>
            <Pencil size={13} />
          </label>
          {#if build.current?.name === draft.name}
            <span class="pg-tag accent">当前配置</span>
          {/if}
          {#if build.edited}
            <span class="pg-tag warn">未保存改动</span>
          {:else if taskTag}
            <span class="pg-tag {taskTag.tone}">{taskTag.text}</span>
          {/if}
        </div>
      </div>
    {/if}
    <div class="pg-scroll">
      <div class={["pg-body", { "pg-tight": !!ws.project }]}>
        {#if ws.project}
          <div class="pg-ov">
            {#if snapshot}
              <span class="pg-si {snapshot.build_ok ? "ok" : "bad"}" title={snapshot.build_message}>
                {#if snapshot.build_ok}<CircleCheck size={14} />{:else}<CircleAlert size={14} />{/if}
                {snapshot.build_ok ? "环境可构建" : snapshot.build_message}
              </span>
              <span class="pg-si {snapshot.flash_ok ? "ok" : "bad"}">{snapshot.flash_message}</span>
              <span class="pg-si pg-muted">{snapshot.boards.length} 个板目标</span>
              <span class="pg-snap">快照 #{snapshot.id} · {new Date(snapshot.created_at * 1000).toLocaleTimeString()}</span>
            {:else}
              <span class="pg-si pg-muted">{ws.trusted ? "尚未探测环境" : "未信任工程，暂不执行工具"}</span>
            {/if}
            {#if !ws.trusted}
              <button type="button" class="pg-btn outline sm" onclick={() => void ws.ensureTrusted()}>信任此工程</button>
            {/if}
            {#if !ws.env.profiles.length}
              <button type="button" class="pg-btn outline sm" onclick={() => docs.page("environment")}>配置首个环境</button>
            {:else}
              <button type="button" class="pg-btn outline sm" disabled={build.probing || !draft.env} onclick={probe}>
                <RefreshCw size={13} class={build.probing ? "pg-spin" : ""} />{build.probing ? "探测中…" : "重新探测"}
              </button>
            {/if}
          </div>
          {#if snapshot && Object.keys(snapshot.conflicts).length}
            <ul class="pg-warn-list">
              {#each Object.entries(snapshot.conflicts) as [key, text]}
                <li>{key}：{text}</li>
              {/each}
            </ul>
          {/if}
          <div class="pg-group" inert={build.running}>
            <div class="pg-group-head">构建目标</div>
            <div class="pg-grid" oninput={() => message = ""}>
              <div class="pg-field">
                <div class="pg-field-label"><label for="config-env">Zephyr 环境</label></div>
                <div class="pg-select-wrap">
                  <select id="config-env" aria-label="配置环境" bind:value={draft.env}>
                    {#if !ws.env.profiles.some(p => p.name === draft.env)}
                      <option value={draft.env}>{draft.env ? draft.env + "（不可用）" : "请选择环境"}</option>
                    {/if}
                    {#each ws.env.profiles as profile}
                      <option value={profile.name}>{profile.name}</option>
                    {/each}
                  </select>
                  <ChevronDown size={14} />
                </div>
              </div>
              <div class="pg-field">
                <div class="pg-field-label"><label for="board-target">完整板目标</label></div>
                <div class="pg-ctl">
                  <input id="board-target" class="pg-input mono" bind:this={boardTarget} aria-label="板目标"
                    bind:value={draft.board} placeholder="例如 nucleo_g474re" />
                  {#if snapshot?.boards.length}
                    <button type="button" class="pg-fbtn" aria-label="搜索板卡" aria-expanded={boardPicker} title="搜索板卡"
                      onclick={() => boardPicker = !boardPicker}><FolderSearch size={15} /></button>
                  {/if}
                </div>
              </div>
              <div class="pg-field">
                <div class="pg-field-label"><label for="config-app">应用目录</label></div>
                <input id="config-app" class="pg-input mono" aria-label="应用目录" bind:value={draft.app}
                  placeholder="相对工程根，例如 firmware/ecu_a" />
              </div>
              <div class="pg-field">
                <div class="pg-field-label"><label for="config-dir">构建目录</label></div>
                <input id="config-dir" class="pg-input mono" aria-label="构建目录" bind:value={draft.dir}
                  placeholder="相对工程根，例如 build/sylph_ecu_a" />
              </div>
              <div class="pg-field span2">
                <div class="pg-field-label"><label for="config-runner">烧录 runner</label><span class="pg-opt">可选</span></div>
                <input id="config-runner" class="pg-input mono" aria-label="烧录 runner" bind:value={draft.runner}
                  placeholder="留空则按构建产物 runners.yaml" />
              </div>
            </div>
          </div>
          <div class="pg-group" inert={build.running}>
            <div class="pg-group-head">构建参数<small>可选</small></div>
            <div class="pg-grid" oninput={() => message = ""}>
              <div class="pg-field span2">
                <div class="pg-field-label">
                  <label for="config-conf">额外配置文件</label>
                  <span class="pg-opt">EXTRA_CONF_FILE · 每行一个 .conf</span>
                </div>
                <textarea id="config-conf" class="pg-input pg-textarea mono" rows="2" aria-label="额外配置文件"
                  bind:value={draft.extra_conf} placeholder="相对应用目录，例如 boards/nucleo_g474re.conf"></textarea>
              </div>
              <div class="pg-field span2">
                <div class="pg-field-label">
                  <label for="config-overlay">DTC overlay</label>
                  <span class="pg-opt">EXTRA_DTC_OVERLAY_FILE · 每行一个 .overlay</span>
                </div>
                <textarea id="config-overlay" class="pg-input pg-textarea mono" rows="2" aria-label="DTC overlay"
                  bind:value={draft.dtc_overlay} placeholder="相对应用目录，例如 boards/extra.overlay"></textarea>
              </div>
              <div class="pg-field span2">
                <div class="pg-field-label">
                  <label for="config-args">额外参数</label>
                  <span class="pg-opt">白名单：仅 -DCONFIG_&lt;名称&gt;=&lt;值&gt;</span>
                </div>
                <textarea id="config-args" class="pg-input pg-textarea mono" rows="2" aria-label="额外参数"
                  bind:value={draft.extra_args} placeholder={"每行一个，例如 -DCONFIG_LOG=y\n值不能含空白；同一名称不可重复"}></textarea>
                <small class="pg-hint">缓存与当前参数不一致时会阻断，需换用新构建目录。</small>
              </div>
            </div>
          </div>
          {#if boardPicker && snapshot?.boards.length}
            <div class="pg-picker">
              <input class="pg-input" aria-label="搜索板卡" placeholder="筛选板卡" bind:value={boardQuery} />
              <div class="pg-picker-chips">
                {#each boardOptions as board}
                  <button type="button" class="pg-chip"
                    onclick={() => { draft.board = board; boardPicker = false; boardQuery = ""; message = ""; }}>{board}</button>
                {:else}
                  <span class="pg-muted">没有匹配的板卡</span>
                {/each}
              </div>
            </div>
          {/if}
          {#if build.validation && !build.edited}
            <div class={["pg-check", { failed: !build.validation.ok }]}>
              <strong>目录校验：{build.validation.ok ? "通过" : "存在阻断"}</strong>
              <span>{build.validation.dir}
                {build.validation.exists ? (build.validation.empty ? "（空目录）" : "（已有缓存）") : "（尚未创建）"}
              </span>
              {#if build.validation.messages.length}
                <ul class="pg-warn-list">
                  {#each build.validation.messages as item}<li>{item}</li>{/each}
                </ul>
              {/if}
              {#if build.validation.cache_path}<small>缓存：{build.validation.cache_path}</small>{/if}
            </div>
          {/if}
          <div class="pg-details">
            <button type="button" class="pg-details-toggle" aria-expanded={detailsOpen} onclick={() => detailsOpen = !detailsOpen}>
              <ChevronRight size={13} />
              <span>工程与探测详情 · {ws.trusted ? "已信任" : "未信任"}{snapshot ? ` · ${Object.keys(snapshot.tools).length} 个工具已定位` : ""}</span>
            </button>
            {#if detailsOpen}
              <div class="pg-detail-panel">
                <div class="pg-detail-row">
                  <p class="pg-path-text">{ws.project.root}</p>
                  {#if ws.trusted}
                    <button type="button" class="pg-btn outline sm" disabled={build.running} onclick={() => ws.revokeTrust()}>撤销信任</button>
                  {/if}
                </div>
                {#if snapshot}
                  <div class="pg-probe-grid">
                    <div class="pg-probe-row"><strong>构建</strong><span class={{ failed: !snapshot.build_ok }}>{snapshot.build_message}</span></div>
                    <div class="pg-probe-row"><strong>烧录</strong><span class={{ failed: !snapshot.flash_ok }}>{snapshot.flash_message}</span></div>
                    <div class="pg-probe-row"><strong>工作区</strong><span>{snapshot.workspace.message}</span></div>
                    <div class="pg-probe-row"><strong>west</strong><span>{snapshot.west.message}</span></div>
                    <div class="pg-probe-row"><strong>板卡</strong><span>{snapshot.boards.length ? snapshot.boards.length + " 个可用" : "未获取到板卡列表"}</span></div>
                    <div class="pg-probe-row"><strong>快照</strong><span>{snapshot.id} · {new Date(snapshot.created_at * 1000).toLocaleTimeString()}</span></div>
                  </div>
                  {#if Object.keys(snapshot.tools).length}
                    <div class="pg-tools">
                      {#each Object.entries(snapshot.tools) as [key, info]}
                        <div title={info.path}><span>{key}</span><code>{info.version ?? "版本未知"}</code></div>
                      {/each}
                    </div>
                  {/if}
                {/if}
              </div>
            {/if}
          </div>
        {/if}
        <section class="pg-task" aria-labelledby="task-heading">
          <div class="pg-task-head">
            <h2 id="task-heading">最新任务</h2>
            {#if build.running}
              <span class="pg-tag warn">运行中 · {build.currentAction ? actionLabel(build.currentAction) : "任务"}</span>
            {:else if build.task?.action === "program" && build.task.status === "succeeded"}
              <span class="pg-tag ok">烧录成功，待串口验证</span>
            {:else if build.task?.status === "succeeded" && build.task.action !== "clean" && !build.task.artifacts_ok}
              <span class="pg-tag warn">已编译 · 产物核验未通过</span>
            {:else if build.task}
              <span class="pg-tag {build.task.status === "succeeded" ? "ok" : build.task.status === "cancelled" ? "warn" : "bad"}">{statusLabel(build.task.status)}</span>
            {/if}
            {#if shownTask}
              <span class="pg-tmeta">#{shownTask.task_id} · {actionLabel(shownTask.action)} · 退出码 {shownTask.exit_code ?? "无"}{shownTask.status === "cancelled" ? " · 已取消" : ""}</span>
            {/if}
          </div>
          {#if build.failure}<p class="pg-fail" role="status">{build.failure}</p>{/if}
          {#if shownTask}
            <div class="pg-tmetrics">
              <span>{shownTask.config.name} · {shownTask.config.board}</span>
              {#if shownTask.artifacts.flash_bytes !== null}<span><small>Flash</small>{formatBytes(shownTask.artifacts.flash_bytes)}</span>{/if}
              {#if shownTask.artifacts.ram_bytes !== null}<span><small>RAM</small>{formatBytes(shownTask.artifacts.ram_bytes)}</span>{/if}
            </div>
            <dl class="pg-kv">
              <dt>命令</dt>
              <dd class="pg-code">"{shownTask.exe}" {shownTask.args.map(arg => `"${arg}"`).join(" ")}</dd>
              <dt>工作目录</dt>
              <dd class="pg-code">{shownTask.cwd}</dd>
              {#if build.compileLog}<dt>编译日志</dt><dd class="pg-code">{build.compileLog}</dd>{/if}
              <dt>日志</dt>
              <dd>
                {shownTask.lines_total} 行 · {shownTask.evidence_complete ? "落盘完整" : "证据不完整"}{shownTask.log_path ? " · " + shownTask.log_path : " · 未落盘"}
                <button type="button" class="pg-link" onclick={() => void build.readFullLog()}>查看落盘日志</button>
              </dd>
              <dt>产物核对</dt>
              <dd>{shownTask.action === "clean" ? "清理任务无需核验" : shownTask.artifacts_ok ? "ELF 与 HEX 已核对" : "未通过完整产物核对"}{shownTask.flash_ready && ws.trusted && build.current && JSON.stringify(draft) === JSON.stringify(build.current) ? " · 构建核验通过" : ""}</dd>
              <dt>Runner</dt>
              <dd>配置：{shownTask.config.runner || "（自动）"} · 构建产物：{shownTask.artifacts.runner ?? "未知"}</dd>
              <dt>构建参数</dt>
              <dd>
                {#if taskParams}
                  <div class="pg-params">
                    {#if taskParams.overlay.length}
                      <div><span>overlay</span><code class="pg-code">{taskParams.overlay.join("; ")}</code></div>
                    {/if}
                    {#if taskParams.conf.length}
                      <div><span>conf</span><code class="pg-code">{taskParams.conf.join("; ")}</code></div>
                    {/if}
                    {#if taskParams.args.length}
                      <div><span>参数</span><code class="pg-code">{taskParams.args.join(" ")}</code></div>
                    {/if}
                  </div>
                {:else}
                  <span class="pg-muted">未附加额外参数</span>
                {/if}
              </dd>
              {#if shownTask.artifacts.elf}
                <dt>ELF</dt>
                <dd class="pg-code">{shownTask.artifacts.elf.path} · {shownTask.artifacts.elf.bytes} 字节 · sha256 {shownTask.artifacts.elf.sha256}</dd>
              {/if}
              {#if shownTask.artifacts.hex}
                <dt>HEX</dt>
                <dd class="pg-code">{shownTask.artifacts.hex.path} · {shownTask.artifacts.hex.bytes} 字节 · sha256 {shownTask.artifacts.hex.sha256}</dd>
              {/if}
            </dl>
            {#if shownTask.warnings.length}
              <ul class="pg-warn-list">
                {#each shownTask.warnings as warning}<li>{warning}</li>{/each}
              </ul>
            {/if}
            {#if shownTask.artifacts.sections.length}
              <details class="pg-sub">
                <summary>ELF 段占用（{shownTask.artifacts.sections.length} 个已分配段）</summary>
                <table class="pg-table">
                  <thead><tr><th>段</th><th>大小</th><th>归类</th></tr></thead>
                  <tbody>
                    {#each shownTask.artifacts.sections as section}
                      <tr>
                        <td class="pg-code">{section.name || "（未命名）"}</td>
                        <td>{section.size} ({formatBytes(section.size)})</td>
                        <td>{section.kind}</td>
                      </tr>
                    {/each}
                  </tbody>
                </table>
              </details>
            {/if}
            {#if shownTask.diagnostics.length}
              <div class="pg-diags">
                <h3>诊断（{shownTask.diagnostics.length}）</h3>
                {#each shownTask.diagnostics as diag}
                  <button type="button" class="pg-diag-row {diag.severity}"
                    disabled={!diag.scope || !diag.relative}
                    onclick={() => jumpTo(diag)}
                    title={diag.scope && diag.relative ? "点击跳转到对应文件行" : "无法映射到工程或源码目录"}>
                    {diag.raw_path}:{diag.line}{diag.column ? ":" + diag.column : ""} · {diag.severity}: {diag.message}
                  </button>
                {/each}
              </div>
            {/if}
          {:else}
            <p class="pg-muted pg-task-empty">{build.running ? "构建进行中，实时日志显示在输出面板。" : "尚无构建记录"}</p>
          {/if}
        </section>
      </div>
    </div>
    {#if ws.project}
      <footer class="pg-foot">
        <span class="pg-status" role="status">
          {#if build.running}
            <RefreshCw size={13} class="pg-spin" /><span>构建进行中 · 实时日志显示在输出面板</span>
          {:else if message}
            <Info size={14} /><span>{message}</span>
          {:else if build.edited}
            <CircleAlert size={14} /><span>配置有改动</span>
          {:else}
            <CircleCheck size={14} /><span>配置与磁盘一致</span>
          {/if}
        </span>
        <button type="button" class="pg-btn outline sm" disabled={build.validating} onclick={validateCache}>
          <FolderSearch size={14} />{build.validating ? "校验中…" : "校验目录与缓存"}
        </button>
        <button type="button" class="pg-btn outline sm" disabled={!canRun} onclick={() => runAction("pristine")}>
          <RotateCcw size={14} />Pristine
        </button>
        <button type="button" class="pg-btn outline sm" disabled={!canRun} onclick={() => runAction("clean")}>
          <Trash2 size={14} />Clean
        </button>
        {#if build.edited}
          <button type="button" class="pg-btn outline sm" onclick={() => { build.resetDraft(); message = ""; }}>还原改动</button>
        {/if}
        <button type="button" class="pg-btn primary" onclick={() => saveOnly()}><Save size={14} />保存配置</button>
      </footer>
    {/if}
  </div>
</div>
