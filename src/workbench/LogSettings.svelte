<script lang="ts">
  import { onMount } from "svelte";
  import { FolderOpen } from "@lucide/svelte";
  import { disk } from "../services/workspace";
  import { defaultLogDirectory, logDirectory, saveLogDirectory } from "../services/taskLogs";
  import "./pages.css";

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

<fieldset class="pg-fieldset" disabled={busy}>
  <div class="pg-rows">
    <div class="pg-row pg-row-top">
      <div class="pg-row-text">
        <strong>日志保存目录</strong>
        <span>保存时会创建缺少的目录。所有工程从下次任务起使用此目录，已有日志保留在原处。</span>
        <span>当前目录 <span class="pg-mono-note">{saved ?? fallback}</span></span>
      </div>
      <div class="pg-ctl-col">
        <div class="pg-path-row">
          <span class="pg-igroup pg-path-input">
            <input id="task-log-path" class="mono" aria-label="日志保存目录" bind:value={draft} placeholder={fallback}
              oninput={() => { error = message = ""; }}
              onkeydown={event => {
                if (event.key === "Enter" && !event.isComposing && draft.trim()) void apply();
              }} />
            <button type="button" title="选择日志目录" aria-label="选择日志目录" onclick={browse}><FolderOpen size={15}/></button>
          </span>
          <button type="button" class="pg-btn primary sm" aria-label="保存日志目录" disabled={!draft.trim()} onclick={() => apply()}>保存</button>
          <button type="button" class="pg-btn outline sm" aria-label="恢复默认日志目录" disabled={!saved && !draft} onclick={() => apply(true)}>恢复默认</button>
        </div>
        <span class={["pg-inline-status", { error: !!error }]} role="status">{error || message}</span>
      </div>
    </div>
  </div>
</fieldset>
