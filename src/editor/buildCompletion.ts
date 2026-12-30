import { editor, languages, Range } from "monaco-editor/editor";
import { disk, join, parent } from "../services/workspace";
import type { EditorFile } from "../workbench/sample";
import { createCatalog, type SymbolInfo } from "./buildCatalog";
import { cmakeCommands, kconfigKeywords } from "./buildSyntax";

const kind=languages.CompletionItemKind;
const variables=[
  "CMAKE_CURRENT_SOURCE_DIR","CMAKE_CURRENT_BINARY_DIR","CMAKE_CURRENT_LIST_DIR","CMAKE_CURRENT_LIST_FILE",
  "CMAKE_SOURCE_DIR","CMAKE_BINARY_DIR","CMAKE_MODULE_PATH","CMAKE_BUILD_TYPE","CMAKE_C_STANDARD",
  "CMAKE_CXX_STANDARD","CMAKE_C_COMPILER","CMAKE_EXPORT_COMPILE_COMMANDS","PROJECT_NAME",
  "PROJECT_SOURCE_DIR","PROJECT_BINARY_DIR","ZEPHYR_BASE","ZEPHYR_SDK_INSTALL_DIR","ZEPHYR_TOOLCHAIN_VARIANT",
  "ZEPHYR_MODULES","ZEPHYR_EXTRA_MODULES","APPLICATION_SOURCE_DIR","APPLICATION_BINARY_DIR",
  "BOARD","BOARD_ROOT","BOARD_DIR","SOC_ROOT","DTS_ROOT","CONF_FILE","EXTRA_CONF_FILE",
  "DTC_OVERLAY_FILE","EXTRA_DTC_OVERLAY_FILE","SHIELD","SNIPPET","KCONFIG_ROOT",
];
const templates:Record<string,string>={
  cmake_minimum_required:"VERSION 3.20.0", target_sources:"app PRIVATE $0",
  target_include_directories:"app PRIVATE $0", target_compile_definitions:"app PRIVATE $0",
  target_compile_options:"app PRIVATE $0", target_link_libraries:"app PRIVATE $0",
  zephyr_library_sources_ifdef:"CONFIG_$1 $0", zephyr_sources_ifdef:"CONFIG_$1 $0",
};
const args=["PRIVATE","PUBLIC","INTERFACE","REQUIRED","HINTS","VERSION","STATUS","WARNING","FATAL_ERROR",
  "ON","OFF","TRUE","FALSE","CACHE","FORCE","PARENT_SCOPE","NOT","AND","OR","DEFINED","EXISTS","STREQUAL","app","Zephyr"];

type Model=editor.ITextModel;
type Buffer={model:Model;file:EditorFile};
type Local={variables:Set<string>;commands:Set<string>;symbols:Map<string,SymbolInfo>};

// Cache declarations per model version. Ignore large generated files.
function declarations(model:Model):Local {
  const result:Local={variables:new Set(),commands:new Set(),symbols:new Map()};
  if (model.getValueLength()>256*1024) return result;
  const text=model.getValue();
  if (model.getLanguageId()==="cmake") {
    for (const match of text.matchAll(/^[ \t]*(set|option|foreach|function|macro)\s*\(\s*(\w+)/gim)) {
      if (/^(function|macro)$/i.test(match[1])) result.commands.add(match[2]);
      else result.variables.add(match[2]);
    }
  } else {
    for (const match of text.matchAll(/^[ \t]*(?:menu)?config[ \t]+(\w+)(?:\s+(bool|tristate|hex|int|string)(?:[ \t]+"([^"\n]*)")?)?/gm))
      result.symbols.set(match[1],{type:match[2],prompt:match[3]});
  }
  return result;
}

function quotedOrComment(line:string) {
  let quoted=false;
  for (let i=0;i<line.length;i++) {
    if (line[i]==="\\") i++;
    else if (line[i]==='"') quoted=!quoted;
    else if (!quoted && line[i]==="#") return "comment";
  }
  return quoted ? "quoted" : "code";
}

export function bindBuildCompletions(buffers:Map<string,Buffer>) {
  const catalog=createCatalog();
  const cache=new WeakMap<Model,{version:number;local:Local}>();
  const binding=languages.registerCompletionItemProvider(["cmake","kconfig"],{
    triggerCharacters:["{","=","/"],
    async provideCompletionItems(model,pos,_,token) {
      const buffer=[...buffers.values()].find(b=>b.model===model);
      if (!buffer || buffer.file.readonly) return;
      const {file}=buffer;
      const cmake=file.mode==="cmake";
      const definition=!cmake && /^Kconfig(?:\.|$)/i.test(file.name);
      const line=model.getLineContent(pos.lineNumber);
      const left=line.slice(0,pos.column-1), right=line.slice(pos.column-1);
      const word=left.match(/\w*$/)![0];
      const before=left.slice(0,left.length-word.length);
      const suffix=right.match(/^\w*/)![0];
      const after=right.slice(suffix.length);
      const location=quotedOrComment(left);
      if (location==="comment" || (!cmake && location==="quoted")) return;
      const version=model.getVersionId(), ctx=catalog.context;
      const stale=()=>token.isCancellationRequested || model.isDisposed() ||
        model.getVersionId()!==version || ctx!==catalog.context;
      if (file.scope) await catalog.ready();
      if (stale()) return;
      const range=new Range(pos.lineNumber,pos.column-word.length,pos.lineNumber,pos.column+suffix.length);
      const suggestions:languages.CompletionItem[]=[];
      const seen=new Set<string>();
      function add(label:string, type:languages.CompletionItemKind, detail:string, insertText=label, snippet=false, priority=1) {
        if (seen.has(label)) return;
        seen.add(label);
        suggestions.push({label,kind:type,detail,range,insertText,sortText:priority+label,
          insertTextRules:snippet?languages.CompletionItemInsertTextRule.InsertAsSnippet:undefined});
      }
      const local:Local[]=[];
      for (const b of buffers.values()) {
        if (b.file.scope?.root!==file.scope?.root || !["cmake","kconfig"].includes(b.model.getLanguageId())) continue;
        const version=b.model.getVersionId();
        let saved=cache.get(b.model);
        if (!saved || saved.version!==version) {
          saved={version,local:declarations(b.model)};
          cache.set(b.model,saved);
        }
        local.push(saved.local);
      }
      const assignment=!definition && !cmake;
      const symbol=(name:string)=>local.find(d=>d.symbols.has(name))?.symbols.get(name) ?? catalog.symbols.get(name);
      async function configNames() {
        const prefix=definition ? "" : "CONFIG_";
        const typed=word.toUpperCase();
        function offer(name:string,info:SymbolInfo) {
          const label=prefix+name;
          if (typed && !label.startsWith(typed) && !name.startsWith(typed)) return;
          const detail=[info.type,info.value!==undefined ? "当前构建 "+info.value : ""].filter(Boolean).join(" · ");
          const insert=assignment && !/^\s*=/.test(after) ? label+"=" : label;
          if (seen.has(label)) return;
          add(label,kind.Variable,detail || "Kconfig",insert,false,info.value!==undefined ? 0 : 1);
          const item=suggestions[suggestions.length-1];
          item.documentation=info.prompt;
          if (insert!==label && (info.type==="bool" || info.type==="tristate")) {
            item.command={id:"editor.action.triggerSuggest",title:"选择配置值"};
          }
        }
        for (const d of local) d.symbols.forEach((info,name)=>offer(name,info));
        function collect() {
          for (const [name,info] of catalog.symbols) {
            offer(name,info);
            if (suggestions.length>=180) break;
          }
        }
        collect();
        // On a cold build, keep a specific unmatched query alive until the
        // background definition read completes. Existing matches appear immediately.
        if (!suggestions.length && catalog.definitions) {
          await catalog.definitions;
          if (stale()) return;
          collect();
        }
        return {suggestions,incomplete:true};
      }
      if (assignment) {
        if (!before.trim()) return configNames();
        const key=/^\s*CONFIG_(\w+)\s*=\s*$/.exec(before)?.[1];
        if (!key) return;
        const info=symbol(key);
        if (info?.type==="string") add('""',kind.Value,"字符串",'"$0"',true);
        else if (info?.type==="int" || info?.type==="hex") {
          if (info.value) add(info.value,kind.Value,"当前构建值");
          add(info.type==="hex"?"0x0":"0",kind.Value,info.type);
        } else {
          add("y",kind.Value,"启用","y",false,0);
          add("n",kind.Value,"关闭");
          if (info?.type==="tristate") add("m",kind.Value,"模块");
        }
      } else if (definition) {
        if (!before.trim()) {
          for (const key of kconfigKeywords) add(key,kind.Keyword,"Kconfig 语句");
        } else if (/\b(?:depends\s+on|visible\s+if|select|imply|if|default|range)\s+/i.test(before)) {
          if (/\bdefault\s+$/.test(before)) {
            add("y",kind.Value,"启用"); add("n",kind.Value,"关闭");
          }
          return configNames();
        } else if (/\bdepends\s+$/.test(before)) add("on",kind.Keyword,"depends on");
      } else {
        const variable=/\$(?:ENV|CACHE)?\{$/i.test(before);
        if (/^CONFIG_/i.test(word)) return configNames();
        const dir=/(?:^|[\s("])((?:[\w.-]+\/)+)$/.exec(before)?.[1];
        if (dir && file.scope && ctx?.project.root===file.scope.root && file.relative && !dir.split("/").includes("..")) {
          const path=join(parent(file.relative),dir.slice(0,-1).replace(/^\.\//,""));
          const entries=await disk.list(file.scope,path).catch(()=>[]);
          if (stale()) return;
          for (const e of entries.slice(0,500)) add(e.name, e.dir?kind.Folder:kind.File,dir,e.name+(e.dir?"/":""));
        } else if (!variable && location==="quoted") return;
        else if (!variable && !before.trim()) {
          const command=(name:string,origin:string)=>{
            const hasArgs=/^\s*\(/.test(after);
            const body=Object.hasOwn(templates,name)?templates[name]:"$0";
            add(name,kind.Function,origin,hasArgs?name:name+"("+body+")",!hasArgs);
          };
          for (const d of local) for (const name of d.commands) command(name,"当前工程");
          for (const name of cmakeCommands) command(name,/^zephyr_|_ifn?def$/.test(name)?"Zephyr CMake":"CMake");
        } else {
          if (!variable) for (const arg of args) add(arg,kind.Keyword,"CMake 参数");
          const insert=(name:string)=>name+(variable && !after.startsWith("}") ? "}" : "");
          for (const d of local) for (const name of d.variables) add(name,kind.Variable,"当前文档",insert(name),false,0);
          for (const name of variables) add(name,kind.Variable,"CMake / Zephyr",insert(name));
          if (file.scope) for (const name of catalog.variables) add(name,kind.Variable,"CMakeCache",insert(name));
        }
      }
      return {suggestions};
    },
  });
  return {activate:catalog.activate,dispose:()=>binding.dispose()};
}
