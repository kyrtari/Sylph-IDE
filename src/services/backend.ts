import { invoke, isTauri } from "@tauri-apps/api/core";

export type Backend =
  | { state: "pending" }
  | { state: "ready"; version: string }
  | { state: "error"; message: string };

export async function readBackend(): Promise<Backend> {
  if (!isTauri()) {
    return { state: "error", message: "浏览器预览无法连接 Rust，请使用 Tauri 桌面窗口。" };
  }

  let timeout: ReturnType<typeof setTimeout> | undefined;
  try {
    const version = await Promise.race([
      invoke<string>("backend_version"),
      new Promise<never>((_, reject) => {
        timeout = setTimeout(() => reject(new Error("读取版本超时，请重试。")), 5000);
      }),
    ]);
    if (!version) throw new Error("Rust 未返回版本号。");
    return { state: "ready", version };
  } catch (error) {
    return { state: "error", message: String(error) };
  } finally {
    clearTimeout(timeout);
  }
}
