import { BookOpen, ChartNoAxesColumn, ListTree, Network, SlidersHorizontal } from "@lucide/svelte";

// The registry describes views only. Future providers should start when a view is visible.
export const tools = [
  { id: "outline", title: "代码大纲", icon: ListTree, description: "接入语言服务后，可按函数、类型和宏定位当前文件。" },
  { id: "api", title: "Zephyr API 参考", icon: BookOpen, description: "接入本地 Zephyr 源码和语言服务后，可查看光标处的 API 定义与说明。" },
  { id: "devicetree", title: "Devicetree 查看器", icon: Network, description: "后续从当前构建的 zephyr.dts 读取节点、属性和别名。" },
  { id: "kconfig", title: "Kconfig 快速查询", icon: SlidersHorizontal, description: "后续从当前构建的 .config 查询实际生效的配置值。" },
  { id: "resources", title: "构建资源分析", icon: ChartNoAxesColumn, description: "接入构建产物后，可查看 Flash 和 RAM 占用及其变化。" },
] as const;

type ToolId = (typeof tools)[number]["id"];
const storageKey = "sylph.developerTools.v1";

function load(): ToolId[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(storageKey) ?? "[]");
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
    try {
      localStorage.setItem(storageKey, JSON.stringify(selected));
      persisted = true;
    } catch {
      persisted = false;
    }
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
