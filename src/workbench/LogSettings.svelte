<script lang="ts">
  import { onMount } from "svelte";
  import { FolderOpen } from "@lucide/svelte";
  import { disk } from "../services/workspace";
  import { defaultLogDirectory, logDirectory, saveLogDirectory } from "../services/taskLogs";

  let saved = $state<string | null>(null);
  let fallback = $state("");
  let draft = $state("");
  let busy = $state(true);
  let error = $state("");
  let message = $state("");

  onMount(() => {
    void load();
  });

  async function load() {
    try {
      saved = logDirectory();
      draft = saved ?? "";
      fallback = await defaultLogDirectory();
    } catch (e) {
      error = "读取日志目录失败 · " + String(e);
    } finally {
      busy = false;
    }
  }

  async function browse() {
    busy = true;
    try {
      const path = await disk.pick();
      if (path) {
        draft = path;
        error = message = "";
      }
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function apply(reset = false) {
    busy = true;
    error = message = "";
    try {
      saved = await saveLogDirectory(reset ? null : draft);
      draft = saved ?? "";
      message = reset ? "已恢复默认目录" : "目录已保存";
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<fieldset disabled={busy}>
  <legend>构建与烧录日志</legend>
  <label for="task-log-path">日志保存目录</label>
  <div class="path">
    <input id="task-log-path" bind:value={draft} placeholder={fallback}
      oninput={() => { error = message = ""; }}
      onkeydown={event => {
        if (event.key === "Enter" && !event.isComposing && draft.trim()) void apply();
      }} />
    <button onclick={browse} title="选择日志目录"><FolderOpen size={15}/>浏览…</button>
  </div>
  <div class="actions">
    <button class="primary" disabled={!draft.trim()} onclick={() => apply()}>保存目录</button>
    <button disabled={!saved && !draft} onclick={() => apply(true)}>恢复默认目录</button>
    <span role="status" class={{ error: !!error }}>{error || message}</span>
  </div>
  <p>当前目录　{saved ?? fallback}</p>
  <p>保存时会创建缺少的目录。所有工程从下次任务起使用此目录，已有日志保留在原处。</p>
</fieldset>

<style>
  fieldset { border:1px solid var(--line); min-inline-size:0; margin:16px 0 0; padding:8px 12px 12px; }
  legend { padding:0 5px; }
  .path, .actions { display:flex; align-items:center; gap:8px; margin:6px 0; }
  .actions { flex-wrap:wrap; }
  input { flex:1; min-width:0; padding:5px 7px; font:13px var(--mono); }
  button { padding:5px 10px; gap:5px; background:var(--hover); }
  button:hover:not(:disabled) { background:var(--selection); }
  .primary { background:var(--accent); color:var(--on-accent); }
  .primary:hover:not(:disabled) { background:var(--accent-hover); }
  p, span { color:var(--muted); font-size:12px; overflow-wrap:anywhere; }
  span { flex:1; min-width:100px; }
  p { margin:6px 0 0; user-select:text; }
  .error { color:var(--error); }
</style>
