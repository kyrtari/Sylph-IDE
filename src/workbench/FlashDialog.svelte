<script lang="ts">
  import {onMount} from "svelte";
  import type {Build} from "./build.svelte";
  import type {BuildTask} from "../services/build";
  let {build,task}:{build:Build;task:BuildTask}=$props();
  let dialog:HTMLDialogElement;
  onMount(()=>dialog.showModal());
</script>

<dialog bind:this={dialog} aria-labelledby="flash-title" oncancel={(e)=>{e.preventDefault();build.confirmFlash(false);}}>
  <h2 id="flash-title">确认写入开发板</h2>
  <p>请确认只连接了目标板。写入会覆盖当前固件，开始后无法中途取消。</p>
  <dl>
    <dt>工程</dt><dd>{task.cwd}</dd>
    <dt>配置</dt><dd>{task.config.name} · {task.config.env} · {task.task_id}</dd>
    <dt>板目标</dt><dd>{task.cache.entries.CONFIG_BOARD_TARGET}</dd>
    <dt>烧录器</dt><dd>{build.snapshot?.tools.programmer?.path}</dd>
    <dt>镜像</dt><dd>{task.artifacts.hex?.path}</dd>
    <dt>SHA-256</dt><dd>{task.artifacts.hex?.sha256}</dd>
  </dl>
  <footer>
    <button onclick={()=>build.confirmFlash(false)}>取消</button>
    <button class="write" onclick={()=>build.confirmFlash(true)}>确认烧录</button>
  </footer>
</dialog>
<style>
  dialog { width:min(550px,90vw); padding:20px; background:var(--canvas); color:var(--text); border:1px solid var(--line); box-shadow:0 6px 26px #0003; }
  h2 {margin:0;font-size:17px} p {line-height:1.7}
  dl {display:grid;grid-template-columns:65px 1fr;gap:9px;padding-block:14px;border-block:1px solid var(--line)}
  dt {color:var(--muted)} dd {margin:0;overflow-wrap:anywhere;font:12px/1.5 var(--mono);user-select:text}
  footer {display:flex;justify-content:flex-end;gap:8px} button {border:1px solid var(--line);padding:6px 14px}
  .write {background:var(--accent);color:white}
</style>
