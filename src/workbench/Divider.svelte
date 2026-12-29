<script lang="ts">
  let { label, edge, value, min, max, resize }: {
    label: string;
    edge: "left" | "right" | "bottom";
    value: number;
    min: number;
    max: number;
    resize: (n: number) => void;
  } = $props();

  let start = 0;
  let initial = 0;
  const direction = $derived(edge === "left" ? 1 : -1);
  const axis = (e: PointerEvent) => edge === "bottom" ? e.clientY : e.clientX;
  function change(n: number) {
    resize(Math.max(min, Math.min(n, max)));
  }
</script>

<!-- A focusable ARIA window splitter supports arrow keys as well as pointer dragging. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="divider" data-edge={edge} role="separator"
  aria-label={label} aria-valuemin={min} aria-valuemax={max} aria-valuenow={value}
  aria-orientation={edge === "bottom" ? "horizontal" : "vertical"} tabindex="0"
  onpointerdown={(e) => {
    if (e.button !== 0) return;
    start = axis(e);
    initial = value;
    e.currentTarget.setPointerCapture(e.pointerId);
  }}
  onpointermove={(e) => {
    if (e.currentTarget.hasPointerCapture(e.pointerId)) {
      change(initial + direction * (axis(e) - start));
    }
  }}
  onkeydown={(e) => {
    const keys = edge === "bottom" ? ["ArrowUp", "ArrowDown"] : ["ArrowLeft", "ArrowRight"];
    if (!keys.includes(e.key)) return;
    e.preventDefault();
    change(value + (e.key === keys[0] ? -10 : 10) * direction);
  }}
></div>

<style>
  .divider { z-index: 2; cursor: col-resize; margin-inline: -3px; touch-action: none; }
  [data-edge="left"] { grid-area: 1/3/4/4; }
  [data-edge="right"] { grid-area: 1/5/4/6; }
  [data-edge="bottom"] { grid-area: 2/4; cursor: row-resize; margin: -3px 0; }
  .divider:hover, .divider:focus-visible { background: var(--accent); opacity: .58; outline: none; }
</style>
