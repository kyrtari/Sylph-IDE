<script lang="ts">
  import { tick, untrack } from "svelte";
  import { CircleAlert, CircleCheck, FileSearch, FolderOpen, Info, Pencil, Plus, RefreshCw, ScanSearch, Shield, Trash2 } from "@lucide/svelte";
  import { fields, type Environments, type Paths } from "./environments.svelte";
  import type { Workspace } from "./workspace.svelte";
  import { disk, type Check, type EnvSnapshot, type Suggestion } from "../services/workspace";
  import "./pages.css";

  let { env, ws, applied }: { env: Environments; ws: Workspace; applied: () => void } = $props();
  let editing = $state("");
  let name = $state("");
  let input = $state<Paths>({});
  let checks = $state.raw<Record<string,Check>>({});
  let probeResult = $state.raw<EnvSnapshot | null>(null);
  let message = $state("");
  let busy = $state(false);
  let discovering = $state(false);
  let discovered = $state.raw<Record<string, Suggestion[]>>({});
  let filled = $state.raw<Record<string, Suggestion>>({});
  let notesByField = $state.raw<Record<string, string[]>>({});
  let discoveryNotes = $state.raw<string[]>([]);
  let discoveryRun = 0;
  let removing = $state("");
  function sameValue(a: string, b: string) {
    return a.trim().replaceAll("/", "\\").toLowerCase() === b.trim().replaceAll("/", "\\").toLowerCase();
  }
  function resetDiscovery() {
    discovered = {};
    filled = {};
    notesByField = {};
    discoveryNotes = [];
  }
  function load(id: string) {
    const profile = env.profiles.find(p => p.name === id);
    discoveryRun++;
    resetDiscovery();
    editing = id;
    name = profile?.name ?? (env.profiles.length ? "" : "默认环境");
    input = { ...profile?.input };
    checks = env.current?.name === id ? env.checks : {};
    probeResult = env.current?.name === id ? untrack(() => env.snapshot) : null;
    message = "";
  }
  $effect(() => {
    const id = env.current?.name ?? "";
    untrack(() => load(id));
  });
  function change(key: string, value: string) {
    input[key] = value;
    if (filled[key]) {
      const rest = { ...filled };
      delete rest[key];
      filled = rest;
    }
    checks = {};
    probeResult = null;
    message = "尚未应用";
  }
  function choose(key: string, item: Suggestion) {
    input[key] = item.value;
    filled = { ...filled, [key]: item };
    checks = {};
    probeResult = null;
    message = "尚未应用";
  }
  function clearFilled() {
    const next = { ...input };
    for (const [key, item] of Object.entries(filled)) {
      if (sameValue(next[key] ?? "", item.value)) next[key] = "";
    }
    input = next;
    resetDiscovery();
    checks = {};
    probeResult = null;
    message = "已清空自动填入";
  }
  function askRemove() {
    if (locked || !canRemove) return;
    removing = editing;
  }
  async function removeProfile() {
    const target = removing;
    removing = "";
    if (!target) return;
    try {
      await env.remove(target);
      if (editing === target) load(env.current?.name ?? "");
      await tick();
      message = `已删除环境 · ${target}`;
    } catch (e) { message = String(e); }
  }
  function modal(node: HTMLDialogElement) {
    node.showModal();
    return () => { if (node.open) node.close(); };
  }
  async function discover() {
    if (locked || busy || discovering) return;
    const run = ++discoveryRun;
    discovering = true;
    message = "";
    try {
      const profiles = env.profiles
        .filter(profile => profile.name !== editing)
        .map(profile => ({ name: profile.name, input: profile.input }));
      const result = await disk.discover(profiles);
      if (run !== discoveryRun) return;
      const next = { ...input };
      const chosen: Record<string, Suggestion> = {};
      const all: Record<string, Suggestion[]> = {};
      const fieldNotes: Record<string, string[]> = {};
      const missing: string[] = [];
      let filledCount = 0;
      let keptCount = 0;
      for (const [key, label] of fields) {
        const field = result.fields[key];
        const suggestions = field?.suggestions ?? [];
        if (suggestions.length) all[key] = suggestions;
        if (field?.notes?.length) fieldNotes[key] = field.notes;
        if ((next[key] ?? "").trim()) {
          keptCount++;
        } else if (suggestions.length) {
          next[key] = suggestions[0].value;
          chosen[key] = suggestions[0];
          filledCount++;
        } else {
          missing.push(label.replace("（可选）", ""));
        }
      }
      input = next;
      discovered = all;
      filled = chosen;
      notesByField = fieldNotes;
      discoveryNotes = result.notes ?? [];
      checks = {};
      probeResult = null;
      const parts: string[] = [];
      if (filledCount) parts.push(`已自动填入 ${filledCount} 项`);
      if (keptCount) parts.push(`${keptCount} 项保留现有值`);
      if (missing.length) parts.push(`需手动填写：${missing.join("、")}`);
      if (filledCount) {
        message = parts.join(" · ") + " · 请检查后点击「保存并应用」";
      } else if (missing.length) {
        message = parts.join(" · ");
      } else if (keptCount) {
        message = `${keptCount} 项已填写，未发现可自动填入的空字段`;
      } else {
        message = "未找到可自动填入的路径";
      }
    } catch (e) {
      if (run === discoveryRun) message = "自动探测失败 · " + String(e);
    } finally {
      discovering = false;
    }
  }
  async function pick(key: string, file = false) {
    try {
      const value = await disk.pick(file);
      if (value) change(key,value);
    } catch(e) { message = String(e); }
  }
  async function validate(save: boolean) {
    if (busy) return;
    busy = true;
    try {
      const values = Object.fromEntries(fields.map(([key]) => [key,(input[key] ?? "").trim()]));
      const results = await disk.check(values);
      checks = results;
      probeResult = null;
      const invalid = fields.filter(([key]) => values[key] && !results[key]?.path).length;
      let probed: EnvSnapshot | null = null;
      let note = "";
      if (save) {
        const title = name.trim();
        if (!title) throw new Error("请填写环境名称");
        if (env.profiles.some(p => p.name === title && title !== editing)) throw new Error("已有同名环境");
      }
      if (invalid) {
        if (!save) {
          message = "校验完成 · " + invalid + " 项无效，请修正";
          return;
        }
      } else if (ws.project && disk.desktop) {
        let allowed = ws.trusted;
        if (!allowed && !save) {
          message = "正在请求工程信任…";
          allowed = await ws.ensureTrusted();
          if (!allowed) note = " · 已取消信任，仅完成静态校验";
        }
        if (allowed) {
          try {
            probed = await env.probe(values);
            checks = probed.checks;
            probeResult = probed;
          } catch (e) {
            note = " · 工具探测失败：" + String(e);
          }
        } else if (save) {
          note = " · 工程尚未信任，构建前会请求确认并执行探测";
        }
      } else if (!ws.project) {
        note = " · 打开并信任工程后可执行工具探测";
      }
      if (save) {
        const title = name.trim();
        await env.apply({name:title,input:values},results,editing,probed ?? undefined);
        resetDiscovery();
        applied();
        message = "已保存并应用" + (invalid ? " · " + invalid + " 项无效，请修正" : "") + note;
      } else {
        message = "校验完成" + (invalid ? " · " + invalid + " 项无效，请修正" : "") + note;
      }
    } catch(e) {message = String(e);}
    finally {busy = false;}
  }

  const groups = [
    { title: "源码与 SDK", items: [0, 1, 2, 3] },
    { title: "构建工具", items: [4, 5, 6, 7] },
    { title: "烧录与调试", items: [8, 9, 10] },
  ];
  const locked = $derived(!disk.desktop || busy || env.busy || ws.build.running);
  const canRemove = $derived(!!editing && env.profiles.some(p => p.name === editing) && !locked);
  const checked = $derived(Object.keys(checks).length > 0);
  const invalidCount = $derived(checked
    ? fields.filter(([key]) => (input[key] ?? "").trim() && !checks[key]?.path).length
    : 0);
</script>

<div class="pg-split">
  <aside class="pg-rail">
    <div class="pg-rail-head">
      <div>
        <div class="pg-cap">Zephyr</div>
        <h1>环境</h1>
      </div>
      <div class="pg-rail-tools">
        <button type="button" class="pg-btn sm icon quiet" title="删除环境" aria-label="删除环境"
          disabled={!canRemove} onclick={askRemove}><Trash2 size={15} /></button>
        <button type="button" class="pg-btn sm icon" title="新建环境" aria-label="新建环境"
          disabled={locked} onclick={() => load("")}><Plus size={16} /></button>
      </div>
    </div>
    <div class="pg-list">
      {#each env.profiles as profile (profile.name)}
        {const isCurrent = $derived(env.current?.name === profile.name)}
        {const configured = $derived(fields.filter(([key]) => (profile.input[key] ?? "").trim()).length)}
        <button type="button" class={["pg-item", { "pg-on": editing === profile.name }]}
          disabled={busy || env.busy || ws.build.running}
          onclick={() => load(profile.name)}>
          <span class="pg-led {isCurrent ? (configured === fields.length ? "ok" : "warn") : "idle"}"></span>
          <span class="pg-item-text">
            <strong>{profile.name}</strong>
            <small>{isCurrent ? "当前 · " : ""}{configured} 项已配置</small>
          </span>
        </button>
      {:else}
        <div class="pg-rail-empty">
          <p>尚未保存环境</p>
          <button type="button" class="pg-btn outline sm" disabled={locked || discovering} onclick={discover}>
            {#if discovering}<RefreshCw size={13} class="pg-spin" />{:else}<ScanSearch size={13} />{/if}
            自动探测本机环境
          </button>
        </div>
      {/each}
    </div>
    <div class="pg-rail-note">
      <Shield size={14} />
      <span>路径只保存在本机，不写入系统 PATH。</span>
    </div>
  </aside>
  <div class="pg-pane">
    <div class="pg-head">
      <div class="pg-head-row">
        <label class="pg-title-name">
          <span class="pg-title-auto">
            <span aria-hidden="true">{name || "环境名称"}</span>
            <input aria-label="环境名称" bind:value={name} placeholder="环境名称" />
          </span>
          <Pencil size={13} />
        </label>
        {#if editing && env.current?.name === editing}
          <span class="pg-tag accent">当前环境</span>
        {/if}
        {#if checked}
          {#if invalidCount}
            <span class="pg-tag warn">已校验 · {invalidCount} 项无效</span>
          {:else}
            <span class="pg-tag ok"><CircleCheck size={12} />已校验</span>
          {/if}
        {/if}
      </div>
      {#if !disk.desktop}<p class="pg-notice pg-error-text">请在桌面版中配置本机环境。</p>{/if}
      {#if disk.desktop && ws.project && !ws.trusted}
        <p class="pg-notice">工程尚未信任：可静态校验并保存路径；执行工具探测与构建前会请求一次确认，未信任时不启动外部进程。</p>
      {/if}
    </div>
    <div class="pg-scroll">
      <div class="pg-body">
        {#if discoveryNotes.length}
          <div class="pg-notice pg-discovery" role="status">
            {#each discoveryNotes as note}<p>{note}</p>{/each}
          </div>
        {/if}
        <fieldset class="pg-fieldset" disabled={locked}>
          {#each groups as group}
            <div class="pg-group">
              <div class="pg-group-head">{group.title}</div>
              <div class="pg-grid">
                {#each group.items as i}
                  {const [key, label, hint] = $derived(fields[i])}
                  {const optional = $derived(label.includes("可选"))}
                  {const shown = $derived(label.replace("（可选）", ""))}
                  {const check = $derived(checks[key])}
                  <div class="pg-field">
                    <div class="pg-field-label">
                      <label for={"env-" + key}>{shown}</label>
                      {#if optional}<span class="pg-opt">可选</span>{/if}
                    </div>
                    <div class="pg-ctl">
                      <input id={"env-" + key} class="pg-input mono" value={input[key] ?? ""}
                        placeholder={hint} title={(input[key] ?? "") || hint}
                        oninput={e => change(key, e.currentTarget.value)} />
                      <button type="button" class="pg-fbtn" title={"选择目录 · " + label} aria-label={"选择目录 · " + label}
                        onclick={() => pick(key)}><FolderOpen size={15} /></button>
                      {#if i >= 4}
                        <button type="button" class="pg-fbtn" title={"选择文件 · " + label} aria-label={"选择文件 · " + label}
                          onclick={() => pick(key,true)}><FileSearch size={15} /></button>
                      {/if}
                    </div>
                    {#if filled[key]}
                      <span class="pg-source">自动填入 · 来源：{filled[key].source}{filled[key].detail ? ` · ${filled[key].detail}` : ""}</span>
                    {/if}
                    {#if check}
                      {const bad = $derived(!!(input[key] ?? "").trim() && !check.path)}
                      {const neutral = $derived(!(input[key] ?? "").trim() && !check.path)}
                      {#if neutral}
                        <div class="pg-fstat neutral"><span>{check.message}</span></div>
                      {:else}
                        <div class={["pg-fstat", { bad }]}>
                          {#if bad}<CircleAlert size={12} />{:else}<CircleCheck size={12} />{/if}
                          <span>{check.message} {check.path ?? ""}</span>
                        </div>
                      {/if}
                      {#if check.version}<span class="pg-fmeta">{check.version}</span>{/if}
                      {#if check.detail}<span class="pg-fdetail">{check.detail}</span>{/if}
                      {#if check.conflict}<span class="pg-fwarn">{check.conflict}</span>{/if}
                      {#each check.candidates as item}
                        <button type="button" class="pg-candidate" onclick={() => change(key,item)}>{item}</button>
                      {/each}
                    {:else if notesByField[key]?.length}
                      <div class="pg-fstat neutral"><span>{notesByField[key].join("；")}</span></div>
                    {/if}
                    {#each (discovered[key] ?? []).filter(item => !sameValue(item.value, input[key] ?? "")) as item}
                      <div class="pg-cand-row">
                        <button type="button" class="pg-candidate" onclick={() => choose(key, item)}>{item.value}</button>
                        <span class="pg-cand-src">{item.source}{item.detail ? ` · ${item.detail}` : ""}</span>
                      </div>
                    {/each}
                  </div>
                {/each}
              </div>
            </div>
          {/each}
        </fieldset>
        {#if probeResult}
          <section class="pg-probe" aria-label="工具探测结果">
            <div class="pg-probe-grid">
              <div class="pg-probe-row"><strong>构建环境</strong><span class={{ failed: !probeResult.build_ok }}>{probeResult.build_message}</span></div>
              <div class="pg-probe-row"><strong>烧录环境</strong><span class={{ failed: !probeResult.flash_ok }}>{probeResult.flash_message}</span></div>
              <div class="pg-probe-row"><strong>工作区</strong><span>{probeResult.workspace.message}</span></div>
              {#if probeResult.boards.length}
                <div class="pg-probe-row"><strong>板卡列表</strong><span>{probeResult.boards.length} 个可用</span></div>
              {/if}
              {#if Object.keys(probeResult.conflicts).length}
                <div class="pg-probe-row"><strong>路径提示</strong><span>已优先使用手选路径，子进程 PATH 优先解析所选工具</span></div>
              {/if}
            </div>
            <span class="pg-mono-note pg-probe-foot">快照 {probeResult.id} · {new Date(probeResult.created_at * 1000).toLocaleTimeString()}</span>
          </section>
        {/if}
      </div>
    </div>
    <footer class="pg-foot">
      <span class="pg-status" role="status">
        {#if busy}<RefreshCw size={13} class="pg-spin" /><span>正在校验…</span>
        {:else if discovering}<RefreshCw size={13} class="pg-spin" /><span>正在扫描本机环境…</span>
        {:else if message}<Info size={14} /><span>{message}</span>{/if}
      </span>
      {#if Object.keys(filled).length}
        <button type="button" class="pg-btn outline" disabled={busy || env.busy || discovering} onclick={clearFilled}>清空自动填入</button>
      {/if}
      <button type="button" class="pg-btn outline" disabled={locked || discovering} onclick={discover}>
        {#if discovering}<RefreshCw size={14} class="pg-spin" />{:else}<ScanSearch size={14} />{/if}
        自动探测
      </button>
      <button type="button" class="pg-btn outline" disabled={busy || env.busy || discovering || !disk.desktop} onclick={() => validate(false)}>校验路径</button>
      <button type="button" class="pg-btn primary" disabled={busy || env.busy || discovering || !disk.desktop} onclick={() => validate(true)}>保存并应用</button>
    </footer>
  </div>
</div>
{#if removing}
  <dialog {@attach modal} aria-labelledby="env-remove-title"
    oncancel={(event) => { event.preventDefault(); removing = ""; }}>
    <h2 id="env-remove-title">删除环境「{removing}」？</h2>
    <p>引用它的构建配置需重新选择环境。</p>
    <footer>
      <button type="button" class="secondary" onclick={() => removing = ""}>取消</button>
      <button type="button" class="primary" onclick={() => void removeProfile()}>删除</button>
    </footer>
  </dialog>
{/if}
<style>
  dialog { width: min(420px, 90vw); }
  dialog footer { display: flex; justify-content: flex-end; gap: 8px; margin-top: 18px; }
  dialog button { padding: 5px 13px; }
</style>
