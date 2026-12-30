export type SideView = "files" | "search" | "zephyr";

export function createLayout() {
  let width = $state(window.innerWidth);
  let height = $state(window.innerHeight);
  let side = $state<SideView>("zephyr");
  let leftOpen = $state(true);
  let rightOpen = $state(false);
  let docked = $state(false);
  let output = $state(true);
  let panel = $state<"workbench" | "build" | "terminal" | "serial" | "debug">("workbench");
  let focused = $state(false);
  let preferLeft = $state(true);
  let leftWidth = $state(252);
  let rightWidth = $state(392);
  let outputHeight = $state(201);

  // Keep an editor column even when the window is narrower than both docks.
  const bothFit = $derived(width >= 975);
  const wantsRight = $derived(rightOpen || (docked && output));
  const left = $derived(!focused && leftOpen && (!wantsRight || bothFit || preferLeft));
  const right = $derived(!focused && wantsRight && (!leftOpen || bothFit || !preferLeft));
  const available = $derived(Math.max(270, width - 49 - 374));
  const leftMax = $derived(Math.min(430, available - (right ? 270 : 0)));
  const actualLeft = $derived(Math.min(leftWidth, leftMax));
  const rightMax = $derived(Math.min(540, available - (left ? actualLeft : 0)));
  const actualRight = $derived(Math.min(rightWidth, rightMax));
  const bottomMax = $derived(Math.max(80, Math.min(500, height - 316)));

  function showSide(view: SideView) {
    focused = false;
    preferLeft = true;
    side = view;
    leftOpen = true;
  }
  function showTools() {
    focused = false;
    preferLeft = false;
    docked = false;
    rightOpen = true;
  }

  function openPanel(name:typeof panel) {
    panel=name;
    if (docked) preferLeft=false;
    focused=false;
    output=true;
  }
  return {
    openPanel,
    get panel(){return panel;},
    toggleTerminal(){
      if(panel==="terminal" && output && !focused && (!docked || right)) output=false;
      else openPanel("terminal");
    },
    snapshot() { return {side,leftOpen,output,leftWidth,rightWidth,outputHeight}; },
    restore(value?: Partial<{side:SideView;leftOpen:boolean;output:boolean;leftWidth:number;rightWidth:number;outputHeight:number}>) {
      focused = false;
      panel = "workbench";
      docked = false;
      rightOpen = false;
      side = value?.side === "files" ? "files" : "zephyr";
      leftOpen = value?.leftOpen ?? true;
      output = value?.output ?? true;
      leftWidth = Math.max(190, Number(value?.leftWidth) || 252);
      rightWidth = Math.max(270, Number(value?.rightWidth) || 392);
      outputHeight = Math.max(80, Number(value?.outputHeight) || 201);
    },
    get side() { return side; },
    get sidebar() { return left; },
    get right() { return right; },
    get docked() { return docked; },
    get tools() { return right && rightOpen; },
    get output() { return output && !focused && (!docked || right); },
    moveOutput() {
      docked = !docked;
      rightOpen = false;
      preferLeft = !docked;
    },
    get focused() { return focused; },
    get leftWidth() { return actualLeft; },
    get rightWidth() { return actualRight; },
    get outputHeight() { return Math.min(Math.max(outputHeight, this.bottomMin), bottomMax); },
    get leftMax() { return Math.min(430, available - (right ? actualRight : 0)); },
    get rightMax() { return rightMax; },
    get bottomMin() { return panel === "serial" || panel === "debug" ? Math.min(195, bottomMax) : panel === "terminal" ? 140 : 80; },
    get bottomMax() { return bottomMax; },
    resizeLeft(n: number) { leftWidth = n; },
    resizeRight(n: number) { rightWidth = n; },
    resizeBottom(n: number) { outputHeight = n; },
    resizeWindow() {
      width = window.innerWidth;
      height = window.innerHeight;
    },
    showSide,
    showTools,
    toggleSidebar() {
      if (left) leftOpen = false;
      else showSide(side);
    },
    toggleTools() {
      if (right && rightOpen) rightOpen = false;
      else showTools();
    },
    toggleOutput() {
      output = focused || !output || (docked && !right);
      if (docked && output) preferLeft = false;
      focused = false;
    },
    toggleFocus() { focused = !focused; },
    showOutput() {
      if (docked) preferLeft = false;
      output = true;
      focused = false;
    },
  };
}

export type Layout = ReturnType<typeof createLayout>;
