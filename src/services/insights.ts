import type { ImageStats } from "./build";
import type { Context } from "./language";

export type Item = { line: number; text: string; parent: string };

export function inspectLines(text: string, kconfig: boolean): Item[] {
  const stack: string[] = [];
  const rows: Item[] = [];
  text.split(/\r?\n/).forEach((raw, i) => {
    const value = raw.trim();
    if (kconfig) {
      if (/^(# )?CONFIG_/.test(value)) rows.push({ line: i + 1, text: value, parent: "" });
      return;
    }
    // zephyr.dts appends source locations to each generated line.
    const code = value.replace(/\s*\/\*.*?\*\/\s*$/, "").trim();
    if (!code) return;
    if (code.startsWith("};")) {
      stack.pop();
      return;
    }
    rows.push({ line: i + 1, text: code, parent: stack.at(-1) ?? "" });
    if (code.endsWith("{")) stack.push(code.slice(0, -1).trim());
  });
  return rows;
}

type Usage = { hash: string; flash: number; ram: number };
export function resourceHistory() {
  const history = new Map<string, {current: Usage; previous?: Usage}>();
  function compare(ctx: Context, stats: ImageStats) {
    if (!stats.elf || stats.flash_bytes == null || stats.ram_bytes == null) return;
    const key = JSON.stringify(ctx);
    const entry = history.get(key);
    const current = { hash: stats.elf.sha256, flash: stats.flash_bytes, ram: stats.ram_bytes };
    const previous = entry?.current.hash === current.hash ? entry.previous : entry?.current;
    if (!entry && history.size >= 16) history.delete(history.keys().next().value!);
    history.set(key, {current, previous});
    if (previous) return {flash: current.flash - previous.flash, ram: current.ram - previous.ram};
  }
  return { compare, clear: () => history.clear() };
}
