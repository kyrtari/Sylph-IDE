import { saveSetting, setting } from "../services/settings.svelte";
import { BookOpen, ChartNoAxesColumn, ListTree, Network, SlidersHorizontal } from "@lucide/svelte";

export const tools = [
  { id: "outline", title: "代码大纲", icon: ListTree },
  { id: "api", title: "Zephyr API 参考", icon: BookOpen },
  { id: "devicetree", title: "Devicetree 查看器", icon: Network },
  { id: "kconfig", title: "Kconfig 快速查询", icon: SlidersHorizontal },
  { id: "resources", title: "构建资源分析", icon: ChartNoAxesColumn },
] as const;

type ToolId = (typeof tools)[number]["id"];


function load(): ToolId[] {
  try {
    const saved: unknown = setting("developerTools");
    if (Array.isArray(saved)) return tools.map(t => t.id).filter(id => saved.includes(id));
  } catch {
    // Storage may be unavailable. Keep the selector usable in memory.
  }
  return [];
}

export function createTools() {
  const initial = load();
  let selected = $state.raw(initial);
  let collapsed = $state.raw<ToolId[]>([]);
  let editing = $state(initial.length === 0);
  let persisted = $state(true);

  function select(id: ToolId, enabled: boolean) {
    if (selected.includes(id) === enabled) return;
    selected = enabled ? [...selected, id] : selected.filter(item => item !== id);
    collapsed = collapsed.filter(item => item !== id);
    void saveSetting("developerTools", selected).then(() => persisted = true, () => persisted = false);
  }

  return {
    get selected() { return selected; },
    get collapsed() { return collapsed; },
    get editing() { return editing; },
    get persisted() { return persisted; },
    manage() { editing = !editing; },
    select,
    reveal(id: ToolId) {
      select(id, true);
      collapsed = collapsed.filter(item => item !== id);
      editing = false;
    },
    toggle(id: ToolId) {
      collapsed = collapsed.includes(id)
        ? collapsed.filter(item => item !== id)
        : [...collapsed, id];
    },
  };
}

export type ToolState = ReturnType<typeof createTools>;
