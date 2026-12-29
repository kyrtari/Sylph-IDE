// Pointer capture works even when WebView2 delegates native file drops to Tauri.
export function tabDrag(strip: HTMLElement, moveTab: (from: number, to: number) => void) {
  let cancel: (() => void) | undefined;
  let suppressClick = false;

  function start(event: PointerEvent) {
    if (event.button !== 0 || !event.isPrimary || cancel) return;
    const button = (event.target as Element).closest<HTMLButtonElement>("button.name");
    const tab = button?.closest<HTMLElement>(".tab");
    if (!tab || !button || strip.childElementCount < 2) return;
    const handle = button;
    const source = tab;
    const id = event.pointerId;
    const listeners = new AbortController();
    const options = { signal: listeners.signal };
    let x = event.clientX;
    let y = event.clientY;
    let dragging = false;
    let frame = 0;
    let marker: HTMLElement | undefined;
    let destination = -1;

    function locate() {
      cancelAnimationFrame(frame);
      marker?.removeAttribute("data-drop");
      destination = -1;
      const bounds = strip.getBoundingClientRect();
      if (y < bounds.top - 12 || y > bounds.bottom + 12 ||
          x < bounds.left - 16 || x > bounds.right + 16) return;
      const items = Array.from(strip.children) as HTMLElement[];
      const from = items.indexOf(source);
      if (from < 0) return;
      const edge = x < bounds.left + 24 ? -1 : x > bounds.right - 24 ? 1 : 0;
      if (edge && (edge < 0 ? strip.scrollLeft > 0 :
          strip.scrollLeft + strip.clientWidth < strip.scrollWidth - 1)) {
        strip.scrollLeft += edge * 10;
        frame = requestAnimationFrame(locate);
      }
      // Both the middle of a label and the middle of the whole tab should
      // swap neighbours, even with the close button on the right.
      let slot = items.findIndex((item, i) => {
        const rect = (i < from ? item : item.querySelector(".name")!).getBoundingClientRect();
        return x < rect.left + rect.width / 2 + (i < from ? 1 : -1);
      });
      if (slot === -1) slot = items.length;
      destination = slot > from ? slot - 1 : slot;
      if (destination === from) return;
      marker = items[destination];
      marker.dataset.drop = destination < from ? "before" : "after";
    }

    function update(e: PointerEvent) {
      if (e.pointerId !== id) return;
      x = e.clientX;
      y = e.clientY;
      if (!dragging && Math.abs(x - event.clientX) < 5) return;
      dragging = true;
      source.classList.add("moving");
      strip.classList.add("sorting");
      locate();
    }

    function finish(commit = false) {
      listeners.abort();
      cancelAnimationFrame(frame);
      cancel = undefined;
      marker?.removeAttribute("data-drop");
      strip.classList.remove("sorting");
      source.classList.remove("moving");
      if (handle.hasPointerCapture(id)) handle.releasePointerCapture(id);
      if (!dragging) return;
      // A captured pointerup also produces a click on the original button.
      suppressClick = true;
      setTimeout(() => { suppressClick = false; }, 0);
      if (commit && destination >= 0 && source.parentElement === strip) {
        moveTab(Array.from(strip.children).indexOf(source), destination);
      }
    }

    cancel = () => finish();
    handle.setPointerCapture(id);
    handle.addEventListener("pointermove", update, options);
    handle.addEventListener("pointerup", e => {
      if (e.pointerId !== id) return;
      if (dragging) update(e);
      finish(true);
    }, options);
    handle.addEventListener("lostpointercapture", cancel, options);
    handle.addEventListener("pointercancel", cancel, options);
    window.addEventListener("blur", cancel, options);
    window.addEventListener("keydown", e => {
      if (e.key !== "Escape") return;
      e.stopPropagation();
      finish();
    }, { ...options, capture: true });
  }
  function click(e: MouseEvent) {
    if (suppressClick) e.stopPropagation();
  }
  strip.addEventListener("pointerdown", start);
  strip.addEventListener("click", click, true);
  return () => {
    cancel?.();
    strip.removeEventListener("pointerdown", start);
    strip.removeEventListener("click", click, true);
  };
}
