import { onDestroy } from "svelte";
import type { Command } from "./commands";

export function createShortcuts(commands: Command[], palette: () => void, exitFocus: () => void) {
  const actions = new Map<string, () => void>();
  for (const command of commands) {
    if (command.shortcut) actions.set(command.shortcut.toUpperCase(), command.run);
  }
  actions.set("CTRL+SHIFT+P", palette);
  actions.set("F1", palette);

  let pending = $state(false);
  let timeout: number | undefined;
  function cancel() {
    window.clearTimeout(timeout);
    pending = false;
  }
  onDestroy(cancel);

  function handle(event: KeyboardEvent) {
    if (event.defaultPrevented || event.isComposing || event.keyCode === 229 ||
        event.metaKey || event.getModifierState("AltGraph") || document.querySelector("dialog[open]")) {
      cancel();
      return;
    }
    if (["Control", "Alt", "Shift"].includes(event.key)) return;

    const key = (event.ctrlKey ? "CTRL+" : "") + (event.shiftKey ? "SHIFT+" : "") +
      (event.altKey ? "ALT+" : "") + event.key.toUpperCase();
    if (event.target instanceof HTMLElement && event.target.closest(".xterm") && key !== "CTRL+`") return;
    const inEditor = event.target instanceof HTMLElement && !!event.target.closest(".monaco-editor");
    const typing = event.target instanceof HTMLElement && !inEditor &&
      (event.target.isContentEditable || event.target.matches("input, textarea, select"));

    if (pending) {
      if (event.repeat) return;
      cancel();
      const chord = actions.get("CTRL+K " + key);
      if (key === "ESCAPE" || chord) {
        event.preventDefault();
        chord?.();
        return;
      }
    }
    if (key === "CTRL+K" && !typing && !inEditor) {
      event.preventDefault();
      if (!event.repeat) {
        pending = true;
        timeout = window.setTimeout(cancel, 2500);
      }
      return;
    }
    if (key === "ESCAPE" && !typing) {
      exitFocus();
      return;
    }
    const action = actions.get(key);
    if (action) {
      event.preventDefault();
      if (!event.repeat) action();
    }
  }

  return { handle, cancel, get pending() { return pending; } };
}
