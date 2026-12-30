import { flushSettings } from "./settings.svelte";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Documents } from "../workbench/documents.svelte";

export function guardWindow(docs: Documents, report: (reason: string) => void, remember: () => void, saving: () => boolean) {
  if (!isTauri()) {
    function beforeUnload(event: BeforeUnloadEvent) {
      if (!docs.unsaved.length) return;
      event.preventDefault();
      event.returnValue = true;
    }
    window.addEventListener("beforeunload", beforeUnload);
    return () => window.removeEventListener("beforeunload", beforeUnload);
  }

  const app = getCurrentWindow();
  const listening = app.onCloseRequested(event => {
    if (saving()) {
      event.preventDefault();
      report("文件操作或构建任务进行中，请稍后退出。");
      return;
    }
    event.preventDefault();
    function quit() {
      remember();
      void flushSettings().then(() => app.destroy()).catch(error => report("窗口关闭失败，修改仍保留。" + String(error)));
    }
    if (docs.unsaved.length) docs.requestExit(quit);
    else quit();
  }).catch(error => report("窗口关闭保护初始化失败。" + String(error)));

  return () => { void listening.then(unlisten => unlisten?.()); };
}
