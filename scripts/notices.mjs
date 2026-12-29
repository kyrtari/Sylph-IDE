// Keep third-party text out of version-controlled product docs and the startup path.
import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";

const read = path => readFileSync(path, "utf8").replaceAll("\r\n", "\n").trim();
const cargo = (cmd, ...args) => execFileSync("cargo", [
  cmd, "--manifest-path", "src-tauri/Cargo.toml", "--locked", "--offline", ...args,
], { encoding: "utf8", maxBuffer: 32 * 1024 * 1024, windowsHide: true });

export function notices(version) {
  const target = "x86_64-pc-windows-msvc";
  const metadata = JSON.parse(cargo("metadata", "--format-version", "1", "--filter-platform", target));
  const tree = cargo("tree", "--target", target, "--edges", "normal", "--prefix", "none");
  const crates = new Map(metadata.packages.map(p => [p.name + " v" + p.version, p]));
  const keys = new Set(tree.trim().split(/\r?\n/).map(line => line.split(" (")[0]));
  if (!keys.delete("sylph-ide v" + version)) throw Error("Rust and npm versions differ");
  const sections = ["Sylph IDE " + version + " — Third-party notices",
    "Original sources of Rust dependencies, including MPL-2.0 components, are available at the versioned links below."];
  const texts = new Map();
  function add(name, license, url, files) {
    const refs = [];
    for (const text of files) {
      if (!text) throw Error("Missing license text: " + name);
      if (!texts.has(text)) texts.set(text, texts.size + 1);
      refs.push("[" + texts.get(text) + "]");
    }
    if (!refs.length || !license) throw Error("Check license metadata: " + name);
    sections.push(name + " (" + license + ") " + refs.join(" ") + "\n" + url);
  }

  const frontend = JSON.parse(read("dist/.vite/licenses.json"));
  for (const pkg of frontend) {
    const files = [pkg.text];
    if (pkg.name === "monaco-editor") files.push(read("node_modules/monaco-editor/ThirdPartyNotices.txt"));
    add(pkg.name + " " + pkg.version, pkg.identifier,
      "https://www.npmjs.com/package/" + pkg.name + "/v/" + pkg.version, files);
  }

  const sibling = name => {
    const pkg = [...crates.values()].find(pkg => pkg.name === name);
    return read(join(dirname(pkg.manifest_path), "LICENSE"));
  };
  for (const key of [...keys].sort()) {
    const pkg = crates.get(key);
    if (!pkg?.source?.startsWith("registry+")) throw Error("Check crate source: " + key);
    const dir = dirname(pkg.manifest_path);
    const files = readdirSync(dir).filter(n => /^(licen[cs]e|unlicense|copying|copyright|notice|thirdparty)/i.test(n))
      .sort().map(n => read(join(dir, n)));
    // These crates publish from subdirectories without the repository's shared license.
    if (pkg.name === "alloc-stdlib" && !files.length) files.push(sibling("alloc-no-stdlib"));
    if (pkg.name === "selectors" && !files.length) files.push(sibling("cssparser"));
    // https://github.com/wravery/webview2-rs/blob/edc2caf886175ccaebe86078c9cfe1ae2a187328/LICENSE
    if (pkg.repository === "https://github.com/wravery/webview2-rs" && !files.length)
      files.push(read("scripts/licenses/webview2-rs.txt"));
    add(key, pkg.license, "https://crates.io/api/v1/crates/" + pkg.name + "/" + pkg.version + "/download", files);
  }
  console.log("Notices:", frontend.length, "frontend packages,", keys.size, "crates");
  for (const [text, id] of texts) sections.push("[" + id + "]\n" + text);
  return sections.join("\n\n") + "\n";
}
