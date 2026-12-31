<script lang="ts">
  import { Code, Database, Info, Minus, Plus, RefreshCw, ScrollText, Sun } from "@lucide/svelte";
  import type { Backend } from "../services/backend";
  import type { Preferences } from "./preferences.svelte";
  import { disk } from "../services/workspace";
  import CacheSettings from "./CacheSettings.svelte";
  import LogSettings from "./LogSettings.svelte";
  import "./pages.css";

  let { page, close, prefs, backend, reading, refresh }: {
    page: "settings" | "runtime";
    close: () => void;
    prefs: Preferences;
    backend: Backend;
    reading: boolean;
    refresh: () => void;
  } = $props();

  const catalog = [
    { key: "appearance", label: "外观", icon: Sun },
    { key: "editor", label: "代码编辑器", icon: Code },
    ...(disk.desktop ? [
      { key: "storage", label: "索引与缓存", icon: Database },
      { key: "logs", label: "任务日志", icon: ScrollText },
    ] : []),
  ];

  let active = $state("appearance");
  let scroller = $state<HTMLElement>();
  let lockUntil = 0;
  const sectionEls: Record<string, HTMLElement> = {};

  function track(key: string) {
    return (node: HTMLElement) => {
      sectionEls[key] = node;
      return () => { delete sectionEls[key]; };
    };
  }

  function go(key: string) {
    active = key;
    lockUntil = performance.now() + 250;
    sectionEls[key]?.scrollIntoView({ block: "start" });
  }

  function onScroll() {
    if (!scroller || performance.now() < lockUntil) return;
    const top = scroller.getBoundingClientRect().top + 28;
    let current = catalog[0].key;
    for (const item of catalog) {
      const el = sectionEls[item.key];
      if (el && el.getBoundingClientRect().top <= top) current = item.key;
    }
    if (scroller.scrollTop + scroller.clientHeight >= scroller.scrollHeight - 2) {
      current = catalog[catalog.length - 1].key;
    }
    if (current !== active) active = current;
  }

  function stepFont(delta: number) {
    const next = Math.max(11, Math.min(22, prefs.values.fontSize + delta));
    if (next !== prefs.values.fontSize) prefs.update({ fontSize: next });
  }
</script>

{#snippet themeTile(kind: "dark" | "light", name: string, desc: string)}
  <button type="button" class={["pg-ttile", { "pg-on": prefs.values.dark === (kind === "dark") }]}
    data-t={kind} aria-pressed={prefs.values.dark === (kind === "dark")}
    onclick={() => prefs.update({ dark: kind === "dark" })}>
    <span class="pg-tmini" aria-hidden="true">
      <span class="pg-tm-top"><i class="pg-tm-mark"></i><i class="pg-tm-pill"></i><i class="pg-tm-pill s"></i></span>
      <span class="pg-tm-body">
        <span class="pg-tm-side"><i></i><i></i><i></i><i></i><i></i></span>
        <span class="pg-tm-code">
          <span class="pg-tm-line hi"><i style="width:15%;background:var(--tm-c4)"></i><i style="width:27%;background:var(--tm-c1)"></i><i style="width:12%;background:var(--tm-c3)"></i></span>
          <span class="pg-tm-line"><i style="width:9%;background:var(--tm-c5)"></i><i style="width:33%;background:var(--tm-c2)"></i></span>
          <span class="pg-tm-line"><i style="width:21%;background:var(--tm-c4)"></i><i style="width:15%;background:var(--tm-c1)"></i><i style="width:17%;background:var(--tm-c3)"></i></span>
          <span class="pg-tm-line"><i style="width:8%;background:var(--tm-c5)"></i><i style="width:25%;background:var(--tm-c1)"></i></span>
          <span class="pg-tm-line"><i style="width:29%;background:var(--tm-c2)"></i><i style="width:9%;background:var(--tm-c5)"></i></span>
        </span>
      </span>
    </span>
    <span class="pg-tlabel">
      <span class="pg-tradio"></span>
      <span class="pg-tname">{name}</span>
      <span class="pg-tdesc">{desc}</span>
    </span>
  </button>
{/snippet}

{#if page === "settings"}
  <div class="pg-split">
    <aside class="pg-rail">
      <div class="pg-rail-head">
        <div>
          <div class="pg-cap">工作台</div>
          <h1>设置</h1>
        </div>
      </div>
      <nav class="pg-nav" aria-label="设置分组">
        {#each catalog as item (item.key)}
          {const Icon = $derived(item.icon)}
          <button type="button" class={{ "pg-on": active === item.key }}
            aria-current={active === item.key ? "true" : undefined}
            onclick={() => go(item.key)}>
            <Icon size={15} />
            <span>{item.label}</span>
          </button>
        {/each}
      </nav>
      <div class="pg-rail-foot">
        <p class={["pg-meta", { error: !prefs.persisted }]} role="status">
          {prefs.persisted ? "外观与编辑器设置即时生效，自动保存在本机。" : "无法保存设置，本次更改仅在当前窗口生效。"}
        </p>
        <div class="pg-rail-actions">
          <button type="button" class="pg-btn sm" onclick={prefs.reset}>重置外观与编辑器</button>
          <button type="button" class="pg-btn primary sm" onclick={close}>完成</button>
        </div>
      </div>
    </aside>
    <div class="pg-pane">
      <div class="pg-scroll" bind:this={scroller} onscroll={onScroll}>
        <div class="pg-body">
          <section class="pg-section" {@attach track('appearance')} aria-labelledby="sect-appearance">
            <div class="pg-sect-head">
              <h2 id="sect-appearance">外观</h2>
              <p>选择界面配色，切换立即生效并保存在本机。</p>
            </div>
            <div class="pg-theme-grid" role="group" aria-label="颜色主题">
              {@render themeTile("dark", "Sylph 深色", "冷调深青")}
              {@render themeTile("light", "Sylph 浅色", "明亮纸白")}
            </div>
          </section>

          <section class="pg-section" {@attach track('editor')} aria-labelledby="sect-editor">
            <div class="pg-sect-head">
              <h2 id="sect-editor">代码编辑器</h2>
              <p>调整编辑区字号与辅助显示，更改立即应用到已打开的编辑器。</p>
            </div>
            <div class="pg-rows">
              <div class="pg-row">
                <div class="pg-row-text">
                  <strong>字号</strong>
                  <span>编辑器正文大小，11–22 px</span>
                </div>
                <div class="pg-row-ctl">
                  <div class="pg-stepper" role="group" aria-label="编辑器字号">
                    <button type="button" aria-label="减小字号" disabled={prefs.values.fontSize <= 11} onclick={() => stepFont(-1)}><Minus size={13} /></button>
                    <span class="pg-step-val" aria-live="polite">{prefs.values.fontSize}</span>
                    <button type="button" aria-label="增大字号" disabled={prefs.values.fontSize >= 22} onclick={() => stepFont(1)}><Plus size={13} /></button>
                    <span class="pg-step-unit">px</span>
                  </div>
                </div>
              </div>
              <div class="pg-row">
                <div class="pg-row-text">
                  <strong>显示行号</strong>
                  <span>在代码左侧显示行号栏</span>
                </div>
                <button type="button" class="pg-switch" role="switch" aria-checked={prefs.values.numbers}
                  aria-label="显示行号" onclick={() => prefs.update({ numbers: !prefs.values.numbers })}></button>
              </div>
              <div class="pg-row">
                <div class="pg-row-text">
                  <strong>高亮当前行</strong>
                  <span>强调光标所在的编辑行</span>
                </div>
                <button type="button" class="pg-switch" role="switch" aria-checked={prefs.values.highlight}
                  aria-label="高亮当前行" onclick={() => prefs.update({ highlight: !prefs.values.highlight })}></button>
              </div>
              <div class="pg-row">
                <div class="pg-row-text">
                  <strong>自动换行</strong>
                  <span>长行在编辑区宽度内折行显示</span>
                </div>
                <button type="button" class="pg-switch" role="switch" aria-checked={prefs.values.wrap}
                  aria-label="自动换行" onclick={() => prefs.update({ wrap: !prefs.values.wrap })}></button>
              </div>
            </div>
          </section>

          {#if disk.desktop}
            <section class="pg-section" {@attach track('storage')} aria-labelledby="sect-storage">
              <div class="pg-sect-head">
                <h2 id="sect-storage">索引与缓存</h2>
                <p>Sylph Sense 后台索引与缓存位置。</p>
              </div>
              <CacheSettings />
            </section>

            <section class="pg-section" {@attach track('logs')} aria-labelledby="sect-logs">
              <div class="pg-sect-head">
                <h2 id="sect-logs">任务日志</h2>
                <p>构建与烧录日志的保存目录。</p>
              </div>
              <LogSettings />
            </section>
          {/if}
        </div>
      </div>
    </div>
  </div>
{:else}
  <div class="pg-split">
    <aside class="pg-rail">
      <div class="pg-rail-head">
        <div>
          <div class="pg-cap">工作台</div>
          <h1>运行信息</h1>
        </div>
      </div>
      <div class="pg-rail-note">
        <Info size={14} />
        <span>版本与构建信息由本机 Rust 核心提供。</span>
      </div>
    </aside>
    <div class="pg-pane">
      <div class="pg-scroll">
        <div class="pg-body">
          <section class="pg-section" aria-labelledby="sect-runtime">
            <div class="pg-sect-head">
              <h2 id="sect-runtime">Rust 核心</h2>
              <p>桌面端后端进程的版本、构建模式与许可证。</p>
            </div>
            <dl class="pg-kv mono">
              <dt>Rust 核心</dt>
              <dd>
                {#if backend.state === "ready"}v{backend.version}
                {:else if backend.state === "error"}<span class="pg-error-text">{backend.message}</span>
                {:else}读取中…{/if}
              </dd>
              <dt>构建模式</dt>
              <dd>{import.meta.env.DEV ? "开发" : "生产"}</dd>
              <dt>许可证</dt>
              <dd>Apache-2.0</dd>
            </dl>
            <div class="pg-actions-row">
              <button type="button" class="pg-btn primary" disabled={reading} onclick={refresh}>
                <RefreshCw size={14} class={reading ? "pg-spin" : ""} />{reading ? "读取中…" : "重新读取版本"}
              </button>
            </div>
          </section>
        </div>
      </div>
    </div>
  </div>
{/if}
