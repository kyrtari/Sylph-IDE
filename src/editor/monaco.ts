import { editor, Uri, KeyCode, KeyMod } from "monaco-editor/editor";
import EditorWorker from "monaco-editor/editor/editor.worker.js?worker";
import "monaco-editor/editor/browser/coreCommands";
import "monaco-editor/features/codicon/register";
import "monaco-editor/features/clipboard/register";
import "monaco-editor/features/comment/register";
import "monaco-editor/features/contextmenu/register";
import "monaco-editor/features/bracketMatching/register";
import "monaco-editor/features/find/register";
import "monaco-editor/features/gotoLine/register";
import "monaco-editor/features/indentation/register";
import "monaco-editor/features/linesOperations/register";
import "monaco-editor/features/multicursor/register";
import "monaco-editor/features/tokenization/register";
import "monaco-editor/features/wordOperations/register";
import "monaco-editor/languages/definitions/cpp/register";
import "monaco-editor/languages/definitions/ini/register";
import type { EditorFile, Position } from "../workbench/sample";
import type { Preferences } from "../workbench/preferences.svelte";
import type { Documents } from "../workbench/documents.svelte";
import { simpleModeReason } from "./limits";

self.MonacoEnvironment = { getWorker: () => new EditorWorker() };

export interface EditorBridge {
  focus(): void;
  lines(file: EditorFile): string[];
  snapshot(file: EditorFile): { text: string; id: number } | undefined;
  saved(file: EditorFile, id: number): void;
  position(file: EditorFile): Position | undefined;
}

type Buffer = {
  file: EditorFile;
  savedId: number;
  model: editor.ITextModel;
  view: editor.ICodeEditorViewState | null;
  simple?: string;
};

// Register both palettes in the lazy editor chunk, using the same tokens as the shell.
function usePalette(dark: boolean) {
  const name = dark ? "sylph-dark" : "sylph-light";
  const style = getComputedStyle(document.documentElement);
  const color = (key: string) => style.getPropertyValue("--" + key).trim();
  editor.defineTheme(name, {
    base: dark ? "vs-dark" : "vs",
    inherit: true,
    rules: [
      ["comment", "gutter"], ["keyword", "purple"], ["keyword.directive", "blue"],
      ["type", "teal"], ["string", "folder"], ["string.escape", "number"],
      ["number", "number"], ["delimiter", "text"], ["operator", "soft"],
    ].map(([token, key]) => ({token, foreground: color(key).slice(1)})),
    colors: {
      "editor.background": color("canvas"), "editor.foreground": color("text"),
      "editorLineNumber.foreground": color("gutter"), "editorLineNumber.activeForeground": color("text"),
      "editorCursor.foreground": color("accent"), "editor.lineHighlightBackground": color("highlight"),
      "editor.lineHighlightBorder": "#00000000", "editor.selectionBackground": dark ? "#235256" : "#bde5e1",
      "editorIndentGuide.background1": color("line"), "editorIndentGuide.activeBackground1": color("border"),
      "editorWidget.background": color("panel"), "editorWidget.border": color("border"),
      "focusBorder": color("accent"),
    },
  });
  editor.setTheme(name);
}

function appearance(settings: Preferences["values"], simple: boolean): editor.IStandaloneEditorConstructionOptions {
  return {
    fontSize: settings.fontSize,
    lineHeight: Math.round(settings.fontSize * 1.55),
    lineNumbers: settings.numbers ? "on" : "off",
    renderLineHighlight: settings.highlight ? "all" : "none",
    wordWrap: settings.wrap && !simple ? "on" : "off",
    folding: !simple,
    matchBrackets: simple ? "never" : "always",
    bracketPairColorization: { enabled: !simple },
    guides: { indentation: !simple },
    selectionHighlight: !simple,
    occurrencesHighlight: simple ? "off" : "singleFile",
    colorDecorators: !simple,
  };
}

export function mountEditor(host: HTMLElement, docs: Documents, focusMode: () => void, projectActions: { open:()=>void; close:()=>void; save:()=>void }) {
  let appliedDark: boolean | undefined;
  const buffers = new Map<string, Buffer>();
  let current: Buffer | undefined;
  const widget = editor.create(host, {
    model: null,
    automaticLayout: true,
    fontFamily: '"Cascadia Mono", Consolas, "Microsoft YaHei UI", monospace',
    minimap: { enabled: false },
    stickyScroll: { enabled: false },
    scrollBeyondLastLine: false,
    lineNumbersMinChars: 3,
    padding: { top: 9 },
    scrollbar: { verticalScrollbarSize: 10, horizontalScrollbarSize: 10 },
    quickSuggestions: false,
    wordBasedSuggestions: "off",
    ariaLabel: "内存示例编辑器",
  });
  // Dynamic keybindings live in a shared service. Keep their disposal handles with this widget.
  const bindings = [
    ...([
      ["open","打开工程",KeyMod.CtrlCmd | KeyCode.KeyO],
      ["close","关闭工程",KeyCode.KeyF],
      ["save","全部保存",KeyCode.KeyS],
    ] as const).map(([action,label,key])=>widget.addAction({
      id: "sylph." + action, label, keybindings:[KeyMod.chord(KeyMod.CtrlCmd | KeyCode.KeyK,key)],
      run:()=>projectActions[action](),
    })),
    widget.addAction({
      id: "sylph.focus", label: "切换专注模式",
      keybindings: [KeyMod.chord(KeyMod.CtrlCmd | KeyCode.KeyK, KeyCode.KeyZ)],
      run: () => focusMode(),
    }),
    widget.addAction({
      id: "sylph.keep", label: "保留预览标签",
      keybindings: [KeyMod.chord(KeyMod.CtrlCmd | KeyCode.KeyK, KeyCode.Enter)],
      run: () => docs.keep(),
    }),
    widget.onDidChangeCursorPosition(({ position }) => docs.cursor(position.lineNumber, position.column)),
  ];

  function createBuffer(file: EditorFile): Buffer {
    const uri = Uri.from({ scheme: "inmemory", path: "/" + file.path.replaceAll("\\", "/") });
    const simple = simpleModeReason(file.source);
    const model = editor.createModel(file.source, simple ? "plaintext" : file.mode, uri);
    const buffer: Buffer = { file, model, savedId: model.getAlternativeVersionId(), view: null, simple };
    model.onDidChangeContent(() => docs.changed(file, model.getAlternativeVersionId() !== buffer.savedId));
    return buffer;
  }

  function position(file: EditorFile): Position | undefined {
    const pos = widget.getPosition();
    if (current?.file !== file || !pos) return file.position;
    return { row: pos.lineNumber, col: pos.column, top: widget.getScrollTop(), left: widget.getScrollLeft() };
  }

  function show(file?: EditorFile, line?: number) {
    if (current) {
      current.file.position = position(current.file);
      current.view = widget.saveViewState();
    }
    if (!file) {
      widget.setModel(null);
      current = undefined;
      return;
    }
    const buffer = buffers.get(file.path) ?? createBuffer(file);
    buffers.set(file.path, buffer);
    if (current !== buffer) {
      current = buffer;
      widget.updateOptions({ readOnly: !!file.readonly, ariaLabel: file.name + " 编辑器" });
      widget.setModel(buffer.model);
      if (buffer.view) widget.restoreViewState(buffer.view);
      else if (file.position) {
        const {row,col,top,left} = file.position;
        widget.setPosition({lineNumber: row, column: col});
        widget.setScrollPosition({scrollTop: top, scrollLeft: left});
      }
    }
    widget.layout();
    if (line !== undefined) {
      widget.setPosition({ lineNumber: line, column: 1 });
      widget.revealLineInCenterIfOutsideViewport(line);
    }
    const pos = widget.getPosition();
    if (pos) docs.cursor(pos.lineNumber, pos.column);
    widget.focus();
    return buffer.simple;
  }

  return {
    show, position,
    focus() { if (current) widget.focus(); },
    snapshot(file: EditorFile) {
      const model = buffers.get(file.path)?.model;
      if (model) {
        model.pushStackElement();
        return { text: model.getValue(), id: model.getAlternativeVersionId() };
      }
    },
    saved(file: EditorFile, id: number) {
      const buffer = buffers.get(file.path);
      if (!buffer || buffer.file !== file) return;
      buffer.savedId = id;
      docs.changed(file, buffer.model.getAlternativeVersionId() !== id);
    },
    configure(settings: Preferences["values"], simple: boolean) {
      if (appliedDark !== settings.dark) {
        usePalette(settings.dark);
        appliedDark = settings.dark;
      }
      widget.updateOptions(appearance(settings, simple));
    },
    lines(file: EditorFile) { return buffers.get(file.path)?.model.getLinesContent() ?? file.lines; },
    retain(open: EditorFile[]) {
      const paths = new Set(open.map(file => file.path));
      for (const [path, buffer] of buffers) {
        if (paths.has(path)) continue;
        if (current === buffer) show();
        buffer.model.dispose();
        buffers.delete(path);
      }
    },
    dispose() {
      for (const binding of bindings) binding.dispose();
      widget.dispose();
      for (const buffer of buffers.values()) buffer.model.dispose();
      buffers.clear();
    },
  };
}
