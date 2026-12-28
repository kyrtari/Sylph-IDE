// Imported only by the Vite development test. No test API is exposed in the application.
import { editor } from "monaco-editor/editor";

export function stats() {
  const editors = editor.getEditors();
  const active = editors[0];
  return {
    editors: editors.length,
    models: editor.getModels().map(model => model.uri.path).sort(),
    language: active?.getModel()?.getLanguageId(),
    first: active?.getModel()?.getLineContent(1).slice(0, 40),
    top: active?.getScrollTop(),
    position: active?.getPosition(),
    folding: active?.getOption(editor.EditorOption.folding),
  };
}
