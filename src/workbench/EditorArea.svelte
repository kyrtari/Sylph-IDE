<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { Cpu, Hammer, House, Maximize, Minimize, PanelBottom, PanelLeft, PanelRight, Settings, X } from "@lucide/svelte";
  import FileIcon from "./FileIcon.svelte";
  import { tabDrag } from "./tabDrag";
  import type { Layout } from "./layout.svelte";
  import type { Documents, Tab, Page } from "./documents.svelte";
  import type { Preferences } from "./preferences.svelte";
  import EditorHost from "../editor/EditorHost.svelte";

  import type { Workspace } from "./workspace.svelte";
  let { docs, layout, prefs, children, ws }: {
    ws: Workspace;
    docs: Documents;
    layout: Layout;
    prefs: Preferences;
    children: Snippet<[Page]>;
  } = $props();
  const icons = { welcome: House, settings: Settings, runtime: Cpu, environment: Settings, build: Hammer };
  let tabs: HTMLDivElement;
  let mounted = false;
  const activeIndex = $derived(docs.active ? docs.tabs.indexOf(docs.active) : -1);

  $effect(() => {
    const active = docs.active;
    if (activeIndex < 0) return;
    const focus = mounted;
    mounted = true;
    void tick().then(() => {
      if (!active || docs.active !== active) return;
      const button = tabs?.querySelector<HTMLButtonElement>('[aria-current="page"]');
      if (focus && active.kind === "page") button?.focus({ preventScroll: true });
      button?.scrollIntoView({ inline: "nearest", block: "nearest" });
    });
  });

  function preventAutoScroll(event: MouseEvent) {
    if (event.button === 1) event.preventDefault();
  }

  function middleClose(event: MouseEvent, tab: Tab) {
    if (event.button !== 1) return;
    event.preventDefault();
    docs.close(tab);
  }

  function scrollTabs(event: WheelEvent) {
    if (event.ctrlKey || event.deltaX || tabs.scrollWidth <= tabs.clientWidth) return;
    tabs.scrollLeft += event.deltaY;
  }
</script>

<div class="editor">
  <header class="tabbar">
    <div class="tabs" bind:this={tabs} onwheel={scrollTabs} {@attach node => tabDrag(node, docs.moveTab)}>
      {#each docs.tabs as tab (tab.id)}
        <div class={["tab", { active: docs.active === tab, dirty: docs.modified(tab), preview: docs.preview === tab }]}>
          <button class="name" title={(tab.kind === "file" ? tab.file.path : tab.title) + (docs.preview === tab ? "（预览，双击保留）" : "")}
            onclick={() => tab.kind === "file" ? docs.peek(tab.file) : docs.activate(tab)}
            ondblclick={() => docs.keep(tab)} onmousedown={preventAutoScroll} onauxclick={(e) => middleClose(e, tab)}
            aria-current={docs.active === tab ? "page" : undefined}>
            {#if tab.kind === "file"}
              <FileIcon name={tab.file.name} />
            {:else}
              {const Icon = $derived(icons[tab.id])}
              <Icon size={15} />
            {/if}
            {tab.title}
          </button>
          <button class="close" title={"关闭 " + tab.title} onclick={() => docs.close(tab)}
            onmousedown={preventAutoScroll} onauxclick={(e) => middleClose(e, tab)}><X size={14} /></button>
        </div>
      {/each}
    </div>
    <div class="tools" role="group" aria-label="布局">
      <button onclick={layout.toggleSidebar} title="切换侧边栏 (Ctrl+B)" aria-pressed={layout.sidebar}><PanelLeft /></button>
      <button onclick={layout.toggleOutput} title="切换输出面板 (Ctrl+J)" aria-pressed={layout.output}><PanelBottom /></button>
      <button onclick={layout.toggleTools} title="开发辅助工具 (Ctrl+Alt+B)" aria-pressed={layout.right}><PanelRight /></button>
      <button onclick={layout.toggleFocus} title="专注模式 (Ctrl+K Z)" aria-pressed={layout.focused}>
        {#if layout.focused}<Minimize />{:else}<Maximize />{/if}
      </button>
    </div>
  </header>
  {#if docs.tabs.some(tab => tab.kind === "file")}
    <EditorHost {docs} {prefs} {ws} focusMode={layout.toggleFocus} />
  {/if}
  {#if docs.active?.kind === "page"}
    {#key docs.active.id}
      {@render children(docs.active.id)}
    {/key}
  {:else if !docs.active}
    <button class="empty" onclick={() => docs.page("welcome")}><House size={16} />打开欢迎页</button>
  {/if}
</div>

<style>
  .editor { grid-area: 1/1; min-width: 0; min-height: 0; display: flex; flex-direction: column; }
  .tabs { display: flex; flex: 1; overflow-x: auto; scrollbar-width: none; }
  .tab .name { height: 100%; padding: 0 10px; gap: 6px; touch-action: pan-y; }
  .tabs:global(.sorting), .tabs:global(.sorting) button { cursor: grabbing; }
  .tab:global(.moving) { opacity: .55; }
  .tab:global([data-drop="before"]) { box-shadow: inset 3px 0 var(--accent); }
  .tab:global([data-drop="after"]) { box-shadow: inset -3px 0 var(--accent); }
  .preview .name { font-style: italic; }
  .tab .close { opacity: 0; padding: 2px; }
  .dirty .close { opacity: 1; position: relative; }
  .dirty:not(:hover):not(:focus-within) .close :global(svg) { visibility: hidden; }
  .dirty:not(:hover):not(:focus-within) .close::before { content: ""; position: absolute; inset: 5px; border-radius: 50%; background: currentColor; }
  .tab.active .close, .tab:hover .close, .tab:focus-within .close { opacity: 1; }
  .empty { margin: auto; color: var(--accent); padding: 5px 9px; gap: 7px; }
</style>
