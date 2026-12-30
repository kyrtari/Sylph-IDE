import { Channel, invoke } from "@tauri-apps/api/core";
import type { BuildConfig } from "./build";
import type { Scope } from "./workspace";
import type { EditorFile } from "../workbench/sample";

export type Context = { project: Scope; config: BuildConfig; input: Record<string,string> };
export type Point = { line:number; character:number };
export type Span = { start:Point; end:Point };
export type Location = { uri:string; range:Span };
export type Diagnostic = { message:string; range:Span; severity?:number };
export type Report = { uri:string; version?:number; diagnostics:Diagnostic[] };
export type SymbolInfo = { name:string; kind:number; range?:Span; selectionRange?:Span; location?:Location; children?:SymbolInfo[] };
export type Hover = { contents:string | {value:string} | (string | {value:string})[] };
export type Completion = {label:string; detail?:string; insertText?:string; filterText?:string; sortText?:string; kind?:number; textEdit?:{newText:string;range:Span}};
export type CompletionList = {items:Completion[];isIncomplete:boolean};
type Packet = { id?:number; method?:string; params?:unknown; result?:unknown; error?:unknown; closed?:string };

export function fileUri(path:string) {
  return "file:///" + path.replaceAll("\\","/").split("/").map(encodeURIComponent).join("/");
}

export function uriOf(file:EditorFile) {
  return fileUri(file.scope!.root + "/" + file.relative);
}

export function relativeUri(uri:string, root:string) {
  try {
    if (!/^file:\/\/\//i.test(uri)) return;
    const path = decodeURIComponent(uri.slice(8)).replaceAll("\\","/");
    const prefix = root.replaceAll("\\","/") + "/";
    if (!path.toLowerCase().startsWith(prefix.toLowerCase())) return;
    const relative = path.slice(prefix.length);
    if (relative.split("/").every(p => p && p !== "." && p !== ".." && !p.includes(":"))) return relative;
  } catch { /* Ignore malformed or non-local locations. */ }
}

export function hoverText(hover?:Hover) {
  if (!hover) return "";
  return [hover.contents].flat().map(c=>typeof c === "string" ? c : c.value).join("\n\n").trim();
}

export const inspect = <T>(context:Context,tool:string)=>invoke<T>("inspect_build",{context,tool});

export class Language {
  private id = crypto.randomUUID();
  private seq = 0;
  private pending = new Map<number,(value?:unknown)=>void>();
  private stopped = false;
  private writes = Promise.resolve();
  private channel = new Channel<Packet>();
  diagnostics?: (report:Report)=>void;

  constructor(private fail:(error:string)=>void, private progress:(running:boolean)=>void) {
    let indexing: string | number | undefined;
    this.channel.onmessage=message=>{
      if (this.stopped) return;
      if (message.closed) return this.abort(message.closed);
      if (message.method === "window/workDoneProgress/create" && message.id != null) {
        this.send({id:message.id,result:null});
      } else if (message.method === "$/progress") {
        const {token,value} = message.params as {token:string|number;value:{kind:string;title?:string}};
        if (value.kind === "begin" && (token === "backgroundIndexProgress" || /^indexing/i.test(value.title ?? ""))) {
          indexing = token;
          this.progress(true);
        } else if (value.kind === "end" && indexing !== undefined && token === indexing) {
          indexing = undefined;
          this.progress(false);
        }
      } else if (message.method === "textDocument/publishDiagnostics") {
        this.diagnostics?.(message.params as Report);
      } else if (message.id != null) {
        if (message.method) this.send({id:message.id,error:{code:-32601,message:"Unsupported method"}});
        else this.pending.get(message.id)?.(message.result);
      }
    };
  }
  private abort(error:string) {
    if (this.stopped) return;
    this.dispose();
    this.fail(error);
  }
  private send(packet:Packet) {
    // Preserve didOpen/change/request ordering even for large IPC payloads.
    this.writes = this.writes.then(async()=>{
      if (!this.stopped) await invoke("language_message",{id:this.id,message:{jsonrpc:"2.0",...packet}});
    }).catch(e=>this.abort(String(e)));
  }
  notify(method:string,params:unknown) { this.send({method,params}); }
  request<T>(method:string,params:unknown):Promise<T|undefined> {
    if (this.stopped) return Promise.resolve(undefined);
    const id=++this.seq;
    return new Promise(resolve=>{
      const timer=window.setTimeout(()=>{
        this.notify("$/cancelRequest",{id});
        this.pending.get(id)?.();
      },10000);
      this.pending.set(id,value=>{
        clearTimeout(timer);
        this.pending.delete(id);
        resolve((value ?? undefined) as T|undefined);
      });
      this.send({id,method,params});
    });
  }
  async start(context:Context, background:boolean) {
    await invoke("start_language",{id:this.id,context,background,channel:this.channel});
    if (this.stopped) { await invoke("stop_language",{id:this.id});return; }
    const ready=await this.request("initialize",{
      processId:null, rootUri:fileUri(context.project.root),
      capabilities:{window:{workDoneProgress:true},general:{positionEncodings:["utf-16"]},textDocument:{
        publishDiagnostics:{versionSupport:true},
        completion:{completionItem:{snippetSupport:false}},
        hover:{contentFormat:["plaintext"]},
        documentSymbol:{hierarchicalDocumentSymbolSupport:true},
      }},
    });
    if (!ready) throw Error("clangd 初始化失败或超时");
    this.notify("initialized",{});
  }
  dispose() {
    this.stopped=true;
    for (const finish of this.pending.values()) finish();
    void invoke("stop_language",{id:this.id}).catch(()=>{});
  }
}
