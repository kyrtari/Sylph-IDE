<script lang="ts">
  import { FolderOpen, FileSearch, Plus } from "@lucide/svelte";
  import { fields, type Environments, type Paths } from "./environments.svelte";
  import { disk, type Check } from "../services/workspace";

  let { env, applied }: { env: Environments; applied: () => void } = $props();
  let editing = $state("");
  let name = $state("");
  let input = $state<Paths>({});
  let checks = $state.raw<Record<string,Check>>({});
  let message = $state("");
  let busy = $state(false);
  function load(id: string) {
    const profile = env.profiles.find(p => p.name === id);
    editing = id;
    name = profile?.name ?? (env.profiles.length ? "" : "默认环境");
    input = { ...profile?.input };
    checks = env.current?.name === id ? env.checks : {};
    message = "";
  }
  $effect(() => { load(env.current?.name ?? ""); });
  function change(key: string, value: string) {
    input[key] = value;
    checks = {};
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
      const invalid = fields.filter(([key]) => values[key] && !results[key]?.path).length;
      if (save) {
        const title = name.trim();
        if (!title) throw new Error("请填写环境名称");
        if (env.profiles.some(p => p.name === title && title !== editing)) throw new Error("已有同名环境");
        await env.apply({name:title,input:values},results,editing);
        applied();
      }
      message = (save ? "已保存并应用" : "校验完成") + (invalid ? " · " + invalid + " 项无效，请修正" : "");
    } catch(e) {message = String(e);}
    finally {busy = false;}
  }
</script>

<div class="settings">
  <h1>Zephyr 环境</h1>
  <p>手选已有目录或文件，可单独配置源码。未填写的工具保持未配置，不会下载或改用系统 PATH。</p>
  {#if !disk.desktop}<p class="error">请在桌面版中配置本机环境。</p>{/if}
  <fieldset disabled={!disk.desktop || busy || env.busy}>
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
          {#each checks[key].candidates as item}
            <button class="candidate" onclick={() => change(key,item)}>{item}</button>
          {/each}
        {/if}
      </div>
    {/each}
  </fieldset>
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
  fieldset { border: none; margin: 0; padding: 0; min-width: 0; }
  .row, footer { display: flex; gap: 5px; align-items: center; }
  .profiles { padding: 6px 0 14px; border-bottom: 1px solid var(--line); }
  .field { margin: 12px 0; }
  label { display: block; margin: 0 0 4px; }
  input, select { min-width: 0; flex: 1; padding: 4px 6px; height: 29px; }
  button { background: var(--panel); border: 1px solid var(--line); padding: 5px 9px; gap: 4px; min-height: 29px; }
  button:hover:not(:disabled) { background: var(--selection); }
  .candidate { background: transparent; border: none; color: var(--accent); white-space: normal; overflow-wrap: anywhere; }
  footer { position: sticky; bottom: 0; padding: 10px 0; border-top: 1px solid var(--line); background: var(--canvas); }
  span { margin-right: auto; font-size: 12px; }
  .apply { background: var(--accent); color: var(--on-accent); }
  .apply:hover:not(:disabled) { background: var(--accent-hover); }
</style>
