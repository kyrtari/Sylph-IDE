<script lang="ts">
  import { untrack } from "svelte";
  import { FolderOpen, FileSearch, Plus } from "@lucide/svelte";
  import { fields, type Environments, type Paths } from "./environments.svelte";
  import type { Workspace } from "./workspace.svelte";
  import { disk, type Check, type EnvSnapshot } from "../services/workspace";

  let { env, ws, applied }: { env: Environments; ws: Workspace; applied: () => void } = $props();
  let editing = $state("");
  let name = $state("");
  let input = $state<Paths>({});
  let checks = $state.raw<Record<string,Check>>({});
  let probeResult = $state.raw<EnvSnapshot | null>(null);
  let message = $state("");
  let busy = $state(false);
  function load(id: string) {
    const profile = env.profiles.find(p => p.name === id);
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
    checks = {};
    probeResult = null;
    message = "尚未应用";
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
        applied();
        message = "已保存并应用" + (invalid ? " · " + invalid + " 项无效，请修正" : "") + note;
      } else {
        message = "校验完成" + (invalid ? " · " + invalid + " 项无效，请修正" : "") + note;
      }
    } catch(e) {message = String(e);}
    finally {busy = false;}
  }
</script>

<div class="settings">
  <h1>Zephyr 环境</h1>
  <p>手选已有目录或文件，可单独配置源码。未填写的工具保持未配置，不会下载或改用系统 PATH。</p>
  {#if !disk.desktop}<p class="error">请在桌面版中配置本机环境。</p>{/if}
  {#if disk.desktop && ws.project && !ws.trusted}
    <p class="notice">工程尚未信任：可静态校验并保存路径；执行工具探测与构建前会请求一次确认，未信任时不启动外部进程。</p>
  {/if}
  <fieldset disabled={!disk.desktop || busy || env.busy || ws.build.running}>
    <div class="row profiles">
      <select aria-label="切换环境" value={editing} onchange={e => load(e.currentTarget.value)}>
        {#if !editing}<option value="">新环境</option>{/if}
        {#each env.profiles as profile}<option value={profile.name}>{profile.name}{env.current === profile ? " · 当前" : ""}</option>{/each}
      </select>
      <input aria-label="环境名称" bind:value={name} placeholder="环境名称" />
      <button onclick={() => load("")}><Plus size={14}/> 新建</button>
    </div>
    {#each fields as [key,label,hint], i}
      <div class="field">
        <label for={"env-"+key}>{label}</label>
        <div class="row">
          <input id={"env-"+key} value={input[key] ?? ""} placeholder={hint} oninput={e => change(key,e.currentTarget.value)} />
          <button title={"选择目录 · "+label} onclick={() => pick(key)}><FolderOpen size={15}/></button>
          {#if i >= 4}<button title={"选择文件 · "+label} onclick={() => pick(key,true)}><FileSearch size={15}/></button>{/if}
        </div>
        {#if checks[key]}
          <small class={{ error: !!input[key] && !checks[key].path }}>
            {checks[key].message} {checks[key].path ?? ""}
          </small>
          {#if checks[key].version}<small class="meta">{checks[key].version}</small>{/if}
          {#if checks[key].detail}<small class="detail">{checks[key].detail}</small>{/if}
          {#if checks[key].conflict}<small class="warn">{checks[key].conflict}</small>{/if}
          {#each checks[key].candidates as item}
            <button class="candidate" onclick={() => change(key,item)}>{item}</button>
          {/each}
        {/if}
      </div>
    {/each}
  </fieldset>
  {#if probeResult}
    <section class="probe" aria-label="工具探测结果">
      <div>
        <strong>构建环境</strong>
        <span class={{ failed: !probeResult.build_ok }}>{probeResult.build_message}</span>
      </div>
      <div>
        <strong>烧录环境</strong>
        <span class={{ failed: !probeResult.flash_ok }}>{probeResult.flash_message}</span>
      </div>
      <div><strong>工作区</strong><span>{probeResult.workspace.message}</span></div>
      {#if probeResult.boards.length}
        <div><strong>板卡列表</strong><span>{probeResult.boards.length} 个可用，可在「构建配置」中搜索选择</span></div>
      {/if}
      {#if Object.keys(probeResult.conflicts).length}
        <div><strong>路径提示</strong><span>已优先使用手选路径，子进程 PATH 优先解析所选工具</span></div>
      {/if}
      <small class="meta">快照 {probeResult.id} · {new Date(probeResult.created_at * 1000).toLocaleTimeString()}</small>
    </section>
  {/if}
  <footer>
    <span role="status">{busy ? "正在校验…" : message}</span>
    <button disabled={busy || env.busy || !disk.desktop} onclick={() => validate(false)}>校验路径</button>
    <button class="apply" disabled={busy || env.busy || !disk.desktop} onclick={() => validate(true)}>保存并应用</button>
  </footer>
</div>

<style>
  .settings { flex: 1; overflow: auto; width: 100%; max-width: 850px; margin: auto; padding: 18px 5% 0; }
  h1 { font-size: 21px; font-weight: 600; margin: 0; }
  p, small { color: var(--muted); overflow-wrap: anywhere; }
  .notice { color: var(--soft); background: var(--panel); border: 1px solid var(--line); padding: 7px 10px; font-size: 12px; }
  fieldset { border: none; margin: 0; padding: 0; min-width: 0; }
  .row, footer { display: flex; gap: 5px; align-items: center; }
  .profiles { flex-wrap:wrap; padding: 6px 0 14px; border-bottom: 1px solid var(--line); }
  .field { margin: 12px 0; }
  .profiles select, .profiles input { min-width:105px; }
  label { display: block; margin: 0 0 4px; }
  input, select { min-width: 0; flex: 1; padding: 4px 6px; height: 32px; background:var(--field); }
  button { background: var(--panel); border: 1px solid var(--line); padding: 5px 9px; gap: 4px; min-height: 29px; }
  button:hover:not(:disabled) { background: var(--selection); }
  .candidate { background: transparent; border: none; color: var(--accent); white-space: normal; overflow-wrap: anywhere; }
  footer { position: sticky; bottom: 0; padding: 10px 0; border-top: 1px solid var(--line); background: var(--canvas); }
  span { margin-right: auto; font-size: 12px; }
  .apply { background: var(--accent); color: var(--on-accent); }
  .apply:hover:not(:disabled) { background: var(--accent-hover); }
  .meta { display: block; color: var(--muted); font-size: 12px; }
  .detail { display: block; color: var(--soft); font-size: 12px; }
  .warn { display: block; color: var(--error); font-size: 12px; }
  .probe { border: 1px solid var(--line); background: var(--panel); padding: 8px 12px; margin: 6px 0 12px; display: grid; gap: 5px; font-size: 12px; }
  .probe div { display: grid; grid-template-columns: 72px minmax(0, 1fr); gap: 8px; align-items: start; }
  .probe span { margin-right: 0; font-size: 12px; }
  .failed { color: var(--error); }
</style>
