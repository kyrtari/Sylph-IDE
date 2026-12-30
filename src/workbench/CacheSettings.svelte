<script lang="ts">
  import { onMount } from "svelte";
  import { FolderOpen, RefreshCw, Trash2 } from "@lucide/svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { disk } from "../services/workspace";
  import { paths, saveSetting, setting, storage, clearCache, toggleIndex } from "../services/settings.svelte";

  const initial = String(setting("cacheDirectory") ?? "");
  let saved = $state(initial);
  let draft = $state(initial);
  let busy = $state(false);
  let message = $state("");
  let error = $state("");
  let usage = $state("");
  const { defaultCache, file, webCache } = paths();
  const size = (bytes:number) => (bytes / 1048576).toFixed(2) + " MiB";

  async function run(action:()=>Promise<void>) {
    if (busy) return;
    busy = true;
    message = error = "";
    try { await action(); } catch(e) { error = String(e); }
    finally { busy = false; }
  }

  async function measure() {
    const [index, web] = await invoke<[number,number]>("cache_usage");
    usage = "Sylph Sense " + size(index) + "　WebView2 " + size(web);
  }
  onMount(() => { void run(measure); });

  async function apply(reset=false) {
    const path = await invoke<string>("check_cache_directory", {path:reset ? defaultCache : draft.trim()});
    await saveSetting("cacheDirectory", reset ? null : path);
    saved = draft = reset ? "" : path;
    storage.generation++;
    message = "索引目录已更新。旧缓存保留在原处。";
    await measure();
  }
  async function browse() {
    const path = await disk.pick();
    if (path) draft = path;
  }
  async function clear() {
    const web = await clearCache();
    await measure();
    message = web ? "已清理索引并请求 WebView2 清理浏览数据。打开的工程将按需重建索引。"
      : "已清理索引。当前 WebView2 使用其他目录，浏览数据已保留。";
  }
</script>

<fieldset disabled={busy}>
  <legend>Sylph Sense</legend>
  <label><input type="checkbox" checked={storage.background}
    onchange={e=>{const enabled=e.currentTarget.checked;void run(()=>toggleIndex(enabled));}}/>全量后台索引</label>
  <p>索引当前构建配置中的源文件和头文件，支持跨文件跳转和查找引用。关闭后保留已打开文件的补全。</p>
</fieldset>
<fieldset disabled={busy}>
  <legend>缓存与配置</legend>
  <label for="cache-path">缓存目录</label>
  <div class="path">
    <input id="cache-path" bind:value={draft} placeholder={defaultCache}
      onkeydown={e=>{if(e.key==="Enter" && !e.isComposing && draft.trim())void run(()=>apply());}}/>
    <button onclick={()=>run(browse)}><FolderOpen size={15}/>浏览…</button>
  </div>
  <div class="actions">
    <button class="primary" disabled={!draft.trim()} onclick={()=>run(()=>apply())}>保存缓存目录</button>
    <button disabled={!saved && !draft} onclick={()=>run(()=>apply(true))}>恢复默认缓存目录</button>
  </div>
  <p>当前目录　{saved || defaultCache}</p>
  {#if !webCache}
    <p>WebView2 使用外部指定的用户目录，清理时会跳过。</p>
  {:else if webCache !== (saved || defaultCache)}
    <p>WebView2 仍在使用 {webCache}，重启后切换到新目录。</p>
  {/if}
  <div class="actions">
    <button onclick={()=>run(clear)}><Trash2 size={14}/>清理缓存</button>
    <button title="刷新缓存占用" onclick={()=>run(measure)}><RefreshCw size={14}/></button>
    <span>{usage}</span>
  </div>
  <p>清理仅涉及 Sylph 索引和浏览数据。配置、会话及历史日志会保留。</p>
  <p>配置文件　{file}</p>
  <span role="status" class={{error:!!error}}>{error || message}</span>
</fieldset>
