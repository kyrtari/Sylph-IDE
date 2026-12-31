<script lang="ts">
  import { onMount } from "svelte";
  import { FolderOpen, RefreshCw, Trash2 } from "@lucide/svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { disk } from "../services/workspace";
  import { paths, saveSetting, setting, storage, clearCache, toggleIndex } from "../services/settings.svelte";
  import "./pages.css";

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

<fieldset class="pg-fieldset" disabled={busy}>
  <div class="pg-rows">
    <div class="pg-row">
      <div class="pg-row-text">
        <strong>全量后台索引</strong>
        <span>索引当前构建配置中的源文件和头文件，支持跨文件跳转和查找引用。关闭后保留已打开文件的补全。</span>
      </div>
      <button type="button" class="pg-switch" role="switch" aria-checked={storage.background}
        aria-label="全量后台索引"
        onclick={() => { const enabled = !storage.background; void run(() => toggleIndex(enabled)); }}></button>
    </div>
    <div class="pg-row pg-row-top">
      <div class="pg-row-text">
        <strong>缓存目录</strong>
        <span>当前目录 <span class="pg-mono-note">{saved || defaultCache}</span></span>
        {#if !webCache}
          <span>WebView2 使用外部指定的用户目录，清理时会跳过。</span>
        {:else if webCache !== (saved || defaultCache)}
          <span>WebView2 仍在使用 {webCache}，重启后切换到新目录。</span>
        {/if}
        <span>清理仅涉及 Sylph 索引和浏览数据。配置、会话及历史日志会保留。</span>
        <span>配置文件 <span class="pg-mono-note">{file}</span></span>
      </div>
      <div class="pg-ctl-col">
        <div class="pg-path-row">
          <span class="pg-igroup pg-path-input">
            <input id="cache-path" class="mono" aria-label="缓存目录" bind:value={draft} placeholder={defaultCache}
              onkeydown={e=>{if(e.key==="Enter" && !e.isComposing && draft.trim())void run(()=>apply());}}/>
            <button type="button" title="选择目录" aria-label="选择缓存目录" onclick={() => run(browse)}><FolderOpen size={15}/></button>
          </span>
          <button type="button" class="pg-btn primary sm" aria-label="保存缓存目录" disabled={!draft.trim()} onclick={() => run(()=>apply())}>保存</button>
          <button type="button" class="pg-btn outline sm" aria-label="恢复默认缓存目录" disabled={!saved && !draft} onclick={() => run(()=>apply(true))}>恢复默认</button>
        </div>
        <div class="pg-path-row">
          <button type="button" class="pg-btn outline sm" onclick={() => run(clear)}><Trash2 size={14}/>清理缓存</button>
          <button type="button" class="pg-btn outline sm icon" title="刷新缓存占用" aria-label="刷新缓存占用" onclick={() => run(measure)}><RefreshCw size={14}/></button>
          <span class="pg-usage">{usage}</span>
        </div>
        <span class={["pg-inline-status", { error: !!error }]} role="status">{error || message}</span>
      </div>
    </div>
  </div>
</fieldset>
