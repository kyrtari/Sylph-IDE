<script lang="ts">
  import type { Command } from "./commands";
  import { tick } from "svelte";
  import { Search } from "@lucide/svelte";

  let { commands }: { commands: Command[] } = $props();
  let dialog: HTMLDialogElement;
  let input: HTMLInputElement;
  let query = $state("");
  let active = $state(0);
  const filtered = $derived(commands.filter(({ title, shortcut }) =>
    (title + " " + shortcut).toLowerCase().includes(query.trim().toLowerCase()),
  ));

  export function open() {
    query = "";
    active = 0;
    dialog.showModal();
    input.focus();
    void tick().then(() => document.getElementById("commands")?.scrollTo(0, 0));
  }

  function choose(command: Command) {
    dialog.close();
    command.run();
  }

  async function navigate(event: KeyboardEvent) {
    if (event.isComposing || event.keyCode === 229 || !filtered.length) return;
    if (event.key === "Enter") {
      event.preventDefault();
      choose(filtered[active]);
    }
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const delta = event.key === "ArrowUp" ? -1 : 1;
      active = (active + delta + filtered.length) % filtered.length;
      await tick();
      document.getElementById("cmd-" + active)?.scrollIntoView({ block: "nearest" });
    }
  }
</script>

<dialog bind:this={dialog} aria-label="命令面板">
  <div class="search">
    <Search size={18} />
    <input type="text" bind:this={input} bind:value={query} oninput={() => active = 0}
      onkeydown={navigate} placeholder="输入命令名称或快捷键"
      role="combobox" aria-label="搜索命令" aria-expanded="true" aria-controls="commands"
      aria-activedescendant={filtered.length ? "cmd-" + active : undefined} />
    <button onclick={() => dialog.close()} aria-label="关闭命令面板"><kbd>Esc</kbd></button>
  </div>
  <div role="listbox" id="commands" aria-label="可用命令">
    {#each filtered as command, i}
      <button role="option" id={"cmd-" + i} aria-selected={active === i} tabindex="-1"
        onpointermove={() => active = i} onclick={() => choose(command)}>
        {command.title}<span>{command.shortcut}</span>
      </button>
    {:else}
      <p>未找到匹配的命令</p>
    {/each}
  </div>
</dialog>

<style>
  dialog { margin: 5vh auto 0; width: min(520px, 90vw); padding: 5px; border-color: var(--border); border-radius: var(--radius-md); background: var(--panel); box-shadow: var(--shadow-overlay-palette); }
  dialog::backdrop { background: var(--backdrop-palette); }
  .search { display: flex; align-items: center; gap: 8px; padding: 5px 8px; color: var(--accent); background: var(--canvas); border: 1px solid var(--accent); }
  input { flex: 1; border: 0; outline: none; background: transparent; color: var(--text); font: inherit; }
  #commands { margin-top: 6px; max-height: 58vh; overflow: auto; }
  #commands button { width: 100%; justify-content: space-between; padding: 5px 9px; }
  #commands button[aria-selected="true"] { color: var(--text); background: var(--selection); }
  p, span { color: var(--muted); font-size: 12px; }
  p { padding-inline: 12px; }
</style>
