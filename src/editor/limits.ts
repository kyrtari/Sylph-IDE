// Classify once at open. Do not copy the document out of Monaco on every keystroke.
const maxBytes = 2 * 1024 * 1024;
const maxLine = 20_000;

export function simpleModeReason(source: string): string | undefined {
  if (source.length >= maxBytes ||
      (source.length >= maxBytes / 3 && new Blob([source]).size >= maxBytes)) {
    return "文件达到 2 MiB";
  }
  if (source.length < maxLine) return;
  let start = 0;
  for (let i = 0; i < source.length; i++) {
    const code = source.charCodeAt(i);
    if (code === 10 || code === 13) start = i + 1;
    else if (i - start + 1 >= maxLine) return "单行达到 20,000 个 UTF-16 码元";
  }
}
