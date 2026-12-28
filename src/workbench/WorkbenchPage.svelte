<script lang="ts">
  import { Keyboard, RefreshCw } from "@lucide/svelte";
  import type { Backend } from "../services/backend";
  import type { Layout } from "./layout.svelte";
  import type { Preferences } from "./preferences.svelte";

  let { page, close, layout, prefs, backend, reading, refresh, palette }: {
    page: "settings" | "runtime";
    close: () => void;
    layout: Layout;
    prefs: Preferences;
    backend: Backend;
    reading: boolean;
    refresh: () => void;
    palette: () => void;
  } = $props();
</script>

<div class="body">
  {#if page === "settings"}
    <h1>工作台设置</h1>
    <fieldset>
      <legend>外观</legend>
      <label>颜色主题
        <select value={prefs.values.dark ? "dark" : "light"}
          onchange={(event) => prefs.update({ dark: event.currentTarget.value === "dark" })}>
          <option value="light">Sylph 浅色</option>
          <option value="dark">Sylph 深色</option>
        </select>
      </label>
    </fieldset>
    <fieldset>
      <legend>代码编辑器</legend>
      <label>字号 (px)
        <select value={prefs.values.fontSize}
          onchange={(event) => prefs.update({ fontSize: Number(event.currentTarget.value) })}>
          {#each Array(12) as _, i}<option value={i + 11}>{i + 11}</option>{/each}
        </select>
      </label>
      <label><input type="checkbox" checked={prefs.values.numbers}
        onchange={(event) => prefs.update({ numbers: event.currentTarget.checked })} />显示行号</label>
      <label><input type="checkbox" checked={prefs.values.highlight}
        onchange={(event) => prefs.update({ highlight: event.currentTarget.checked })} />高亮当前行</label>
      <label><input type="checkbox" checked={prefs.values.wrap}
        onchange={(event) => prefs.update({ wrap: event.currentTarget.checked })} />自动换行</label>
    </fieldset>
    <div class="buttons">
      <button class="secondary" onclick={prefs.reset}>恢复默认</button>
      <button class="primary" onclick={close}>完成</button>
    </div>
    <p class={{ error: !prefs.persisted }}>{prefs.persisted ? "更改即时生效，自动保存在本机。" : "无法保存设置，本次更改仅在当前窗口生效。"}</p>
    <h2>键盘快捷键</h2>
    <button class="command" onclick={palette}><Keyboard size={16} />命令面板 <kbd>Ctrl+Shift+P</kbd></button>
    <button class="command" onclick={layout.toggleFocus}>专注模式 <kbd>Ctrl+K Z</kbd></button>
  {:else}
    <h1>运行信息</h1>
    <dl>
      <dt>Rust 核心</dt>
      <dd>
        {#if backend.state === "ready"}v{backend.version}
        {:else if backend.state === "error"}<span class="error">{backend.message}</span>
        {:else}读取中…{/if}
      </dd>
      <dt>构建模式</dt><dd>{import.meta.env.DEV ? "开发" : "生产"}</dd>
      <dt>许可证</dt><dd>Apache-2.0</dd>
    </dl>
    <button class="primary" disabled={reading} onclick={refresh}>
      <RefreshCw size={14} />{reading ? "读取中…" : "重新读取版本"}
    </button>
  {/if}
</div>

<style>
  .body { flex: 1; min-height: 0; width: 100%; max-width: 720px; margin: 0 auto; padding: 24px clamp(18px, 4vw, 48px); overflow: auto; }
  h1 { font-size: 21px; font-weight: 600; margin: 0 0 17px; }
  fieldset { border: 1px solid var(--line); min-inline-size: 0; padding: 4px 12px 10px; margin: 0 0 12px; }
  legend { padding: 0 5px; }
  label { display: flex; align-items: center; gap: 7px; min-height: 28px; cursor: pointer; }
  label:has(select) { display: block; margin: 1px 0 6px; }
  select { width: 100%; display: block; margin: 4px 0; height: 27px; padding: 0 5px; }
  input { accent-color: var(--accent); margin: 0; }
  .buttons { display: flex; gap: 8px; }
  .primary, .secondary { padding: 5px 12px; gap: 6px; }
  .primary { background: var(--accent); color: var(--on-accent); }
  .primary:hover:not(:disabled) { background: var(--accent-hover); }
  .secondary { background: var(--hover); }
  .secondary:hover { background: var(--selection); }
  p { font-size: 12px; color: var(--muted); }
  h2 { font-size: 13px; border-top: 1px solid var(--line); padding-top: 16px; margin: 20px 0 8px; }
  .command { width: 100%; gap: 6px; padding: 5px 0; }
  kbd { margin-left: auto; }
  dl { display: grid; grid-template-columns: 84px minmax(0, 1fr); margin-bottom: 18px; user-select: text; }
  dt, dd { padding: 9px 0; margin: 0; border-bottom: 1px solid var(--line); overflow-wrap: anywhere; }
  dt { color: var(--muted); }
  dd { font-family: var(--mono); }
</style>
