import main from "../../samples/hello_sylph/src/main.c?raw";
import cmake from "../../samples/hello_sylph/CMakeLists.txt?raw";
import config from "../../samples/hello_sylph/prj.conf?raw";
import type { Scope } from "../services/workspace";

export type Position = { row: number; col: number; top: number; left: number };
export type EditorFile = {
  path: string; name: string; language: string; mode: string; source: string; eol: string;
  readonly lines: string[];
  scope?: Scope; relative?: string; version?: string; bom?: boolean;
  readonly?: string | null; position?: Position;
};

// Bundled examples are independent of user projects and never request filesystem access.
export const sample = "hello_sylph";
export const files: EditorFile[] = [
  { name: "main.c", path: "src/main.c", language: "C", mode: "c", source: main },
  { name: "CMakeLists.txt", path: "CMakeLists.txt", language: "CMake", mode: "plaintext", source: cmake },
  { name: "prj.conf", path: "prj.conf", language: "Kconfig", mode: "ini", source: config },
].map(({ source, ...file }) => ({
  ...file, source,
  get lines() { return source.trimEnd().split(/\r?\n/); },
  eol: source.includes("\r\n") ? "CRLF" : "LF",
}));

