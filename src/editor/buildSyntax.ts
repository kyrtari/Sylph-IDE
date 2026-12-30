import { languages } from "monaco-editor/editor";

export const cmakeCommands = [
  "add_compile_definitions", "add_compile_options", "add_custom_command", "add_custom_target",
  "add_definitions", "add_executable", "add_library", "add_link_options", "add_subdirectory",
  "cmake_minimum_required", "cmake_parse_arguments", "configure_file", "execute_process",
  "find_package", "find_program", "include", "include_directories", "install", "link_directories",
  "message", "option", "project", "set", "set_property", "set_target_properties",
  "target_compile_definitions", "target_compile_features", "target_compile_options",
  "target_include_directories", "target_link_libraries", "target_link_options", "target_sources",
  "unset", "file", "list", "string", "math", "if", "elseif", "else", "endif", "foreach",
  "endforeach", "while", "endwhile", "function", "endfunction", "macro", "endmacro",
  "zephyr_library", "zephyr_library_named", "zephyr_library_sources", "zephyr_library_sources_ifdef",
  "zephyr_library_sources_ifndef", "zephyr_library_include_directories",
  "zephyr_library_compile_definitions", "zephyr_library_compile_options",
  "zephyr_library_link_libraries", "zephyr_include_directories", "zephyr_compile_definitions",
  "zephyr_compile_options", "zephyr_link_libraries", "zephyr_sources", "zephyr_sources_ifdef",
  "zephyr_sources_ifndef", "zephyr_library_compile_definitions_ifdef", "zephyr_library_compile_options_ifdef",
  "zephyr_library_include_directories_ifdef", "zephyr_library_link_libraries_ifdef", "zephyr_include_directories_ifdef",
  "target_sources_ifdef", "target_sources_ifndef", "target_include_directories_ifdef", "target_link_libraries_ifdef",
  "target_compile_definitions_ifdef", "add_subdirectory_ifdef", "add_subdirectory_ifndef",
  "zephyr_linker_sources", "zephyr_linker_sources_ifdef", "zephyr_cc_option", "zephyr_syscall_header",
  "add_dependencies", "add_test", "find_library", "find_path", "get_property",
  "get_filename_component", "get_target_property", "set_source_files_properties", "return", "break", "continue",
];

export const kconfigKeywords = [
  "mainmenu", "menu", "endmenu", "menuconfig", "config", "choice", "endchoice", "comment",
  "source", "rsource", "osource", "orsource", "if", "endif", "depends on", "select", "imply",
  "default", "def_bool", "def_tristate", "bool", "tristate", "string", "int", "hex", "prompt",
  "range", "visible if", "optional", "help", "---help---",
];

let registered = false;

export function registerBuildSyntax(): void {
  if (registered) return;
  registered = true;
  languages.register({ id: "cmake" });
  languages.register({ id: "kconfig" });

  languages.setLanguageConfiguration("cmake", {
    comments: { lineComment: "#", blockComment: ["#[[", "]]"] },
    brackets: [["(", ")"], ["[", "]"], ["{", "}"]],
    autoClosingPairs: [
      { open: "(", close: ")" }, { open: "[", close: "]" }, { open: "{", close: "}" },
      { open: '"', close: '"', notIn: ["string", "comment"] },
    ],
  });
  languages.setLanguageConfiguration("kconfig", {
    comments: { lineComment: "#" },
    brackets: [["(", ")"]],
    autoClosingPairs: [
      { open: "(", close: ")" }, { open: '"', close: '"', notIn: ["string", "comment"] },
    ],
  });

  languages.setMonarchTokensProvider("cmake", {
    ignoreCase: true,
    tokenizer: {
      root: [
        [/#\[(=*)\[/, { token: "comment", next: "@bracketComment.$1" }],
        [/#.*$/, "comment"],
        [/\[(=*)\[/, { token: "string", next: "@bracketString.$1" }],
        [/"/, { token: "string", next: "@quoted" }],
        { include: "@variable" },
        [/[a-z_][\w]*(?=\s*\()/i, "keyword"],
        [/\b(?:true|false|on|off|yes|no|y|n|ignore|notfound)\b/i, "keyword"],
        [/\b(?:private|public|interface|before|after|required|quiet|system|module|config|cache|force|parent_scope|and|or|not|defined|exists|command|target|policy|test|in_list|matches|strequal|version|hints|status|version_less|version_greater)\b/i, "keyword.directive"],
        [/\b(?:CONFIG_|CMAKE_|ZEPHYR_)\w+/, "type"],
        [/\b\d+(?:\.\d+)*\b/, "number"],
        [/[()\[\]{},;]/, "delimiter"],
        [/[^\s()\[\]{}"#;$,]+/, "identifier"],
        [/\s+/, "white"],
        [/./, "operator"],
      ],
      variable: [
        [/\$(?:ENV|CACHE)?\{[^}]*\}/i, "type"],
        [/\$<[^>]*>/, "type"],
      ],
      quoted: [
        { include: "@variable" },
        [/\\./, "string.escape"],
        [/"/, { token: "string", next: "@pop" }],
        [/[^"\\$]+/, "string"],
        [/\$/, "string"],
      ],
      bracketComment: [
        [/\](=*)\]/, { cases: { "$1==$S2": { token: "comment", next: "@pop" }, "@default": "comment" } }],
        [/[^\]]+|\]/, "comment"],
      ],
      bracketString: [
        [/\](=*)\]/, { cases: { "$1==$S2": { token: "string", next: "@pop" }, "@default": "string" } }],
        [/[^\]]+|\]/, "string"],
      ],
    },
  });

  languages.setMonarchTokensProvider("kconfig", {
    keywords: kconfigKeywords.filter(word => !word.includes(" ")),
    tokenizer: {
      root: [
        [/^\s*#\s*CONFIG_[A-Z0-9_]+\s+is not set\s*$/, "keyword.directive"],
        [/#.*$/, "comment"],
        [/"/, { token: "string", next: "@quoted" }],
        [/\b(?:depends\s+on|visible\s+if)\b/, "keyword"],
        [/---help---/, "keyword"],
        [/\bCONFIG_[A-Za-z0-9_]+\b/, "type"],
        [/\b(?:0[xX][\da-fA-F]+|\d+)\b/, "number"],
        [/\b(?:y|n|m)\b/, "keyword"],
        [/[a-zA-Z_][\w]*/, { cases: { "@keywords": "keyword", "@default": "type" } }],
        [/&&|\|\||!=|<=|>=|[!<>=+\-]/, "operator"],
        [/[()]/, "delimiter"],
        [/\s+/, "white"],
        [/./, "identifier"],
      ],
      quoted: [
        [/\\./, "string.escape"],
        [/"/, { token: "string", next: "@pop" }],
        [/[^"\\]+/, "string"],
      ],
    },
  });
}
