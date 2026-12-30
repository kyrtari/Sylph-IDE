import { storage } from "../services/settings.svelte";
import { Language, relativeUri, uriOf, type Context, type Location } from "../services/language";
import type { Documents } from "./documents.svelte";
import type { Scope } from "../services/workspace";
import type { Build } from "./build.svelte";
import { resourceHistory } from "../services/insights";
import type { Environments } from "./environments.svelte";
import type { EditorFile } from "./sample";
import { simpleModeReason } from "../editor/limits";

export function createIntelligence(docs:Documents, env:Environments, build:Build,
  project:()=>Scope|null, trusted:()=>boolean,
  open:(root:Scope,path:string,keep:boolean,line:number,column:number)=>Promise<void>) {
  let client=$state.raw<Language>();
  let status=$state("");
  let sense=$state<"indexing"|"ready">();
  let retry=$state(0);
  let launching=Promise.resolve();
  type Target={scope:Scope;path:string;line:number;column:number};
  let results=$state.raw<{title:string;targets:Target[]}>();
  const history=resourceHistory();
  $effect(()=>{void project();void trusted();history.clear();});
  const context=$derived.by(():Context|undefined=>{
    const scope=project(), config=build.current;
    if (!scope || !trusted() || !config || build.running || build.edited || env.busy) return;
    const profile=env.profiles.find(p=>p.name===config.env);
    if (profile) return {project:scope,config,input:profile.input};
  });
  const reason=$derived(!project()?"请先打开工程":!trusted()?"请先信任工程":build.running?"正在构建…":
    build.edited?"请先保存或还原构建配置":"请先为构建配置选择环境");
  const source=$derived(env.current?.name===build.current?.env ? env.source : null);
  const eligibility=new WeakMap<EditorFile,boolean>();
  function supported(file?:EditorFile) {
    if (!file?.scope || (file.mode!=="c" && file.mode!=="cpp"))return false;
    if (!eligibility.has(file)) eligibility.set(file,!simpleModeReason(file.source));
    return eligibility.get(file) && file.scope.root === (file.scope.source ? source : project())?.root;
  }
  const needed=$derived(docs.tabs.some(tab=>tab.kind==="file" && supported(tab.file)));
  $effect(()=>{
    void retry;
    void storage.generation;
    const background=storage.background;
    sense=undefined;
    if (storage.clearing) return;
    const ctx=context;
    void source;
    if (!needed || !ctx || !ctx.input.clangd?.trim()) {
      status=!ctx ? reason : "请在「Zephyr 环境」中选择 clangd.exe";
      return;
    }
    let stale=false;
    status="正在启动 clangd…";
    const fail=(error:string)=>{
      if (!stale) {sense=undefined;status=error;client=undefined;results=undefined;}
    };
    const connection=new Language(fail,running=>{
      if (!stale && background) sense=running?"indexing":"ready";
    });
    launching=launching.then(async()=>{
      if (stale) return;
      try {
        await connection.start(ctx,background);
        if (!stale) {client=connection;status="clangd 已就绪";}
      } catch (e) {connection.dispose();fail(String(e));}
    });
    return ()=>{stale=true;sense=undefined;connection.dispose();client=undefined;results=undefined;};
  });
  $effect(()=>{void docs.current;void docs.revision;results=undefined;});

  function locate(item:Location):Target|undefined {
    for (const scope of [source,project()]) {
      if (!scope) continue;
      const path=relativeUri(item.uri,scope.root);
      if (path) return {scope,path,line:item.range.start.line+1,column:item.range.start.character+1};
    }
  }
  function jump(target:Target){
    results=undefined;
    void open(target.scope,target.path,true,target.line,target.column);
  }
  async function navigate(references=false){
    const file=docs.current, conn=client, revision=docs.revision;
    if (!file) return;
    if (!supported(file)) {
      results={title:!file.scope ? "请在本地工程中打开 C/C++ 文件" : "当前文件不支持语义导航，请检查文件类型和关联源码",targets:[]};
      return;
    }
    if (!conn) {results={title:status,targets:[]};return;}
    const params={textDocument:{uri:uriOf(file)},position:{line:docs.line-1,character:docs.column-1},
      ...(references?{context:{includeDeclaration:true}}:{})};
    const found=await conn.request<Location|Location[]>(references?"textDocument/references":"textDocument/definition",params);
    if (file!==docs.current || conn!==client || revision!==docs.revision ||
        docs.line!==params.position.line+1 || docs.column!==params.position.character+1) return;
    const locations=found?[found].flat():[];
    const targets=locations.map(locate).filter((t):t is Target=>!!t);
    if (!references && targets.length===1) jump(targets[0]);
    else results={title:targets.length?(references?"引用":"定义")+" · "+targets.length:
      locations.length?"目标在当前工程和已关联源码之外":"未找到"+(references?"引用":"定义"),targets};
  }

  return {
    get context(){return context;}, get reason(){return reason;},
    get sense(){return sense;},
    get status(){return status;}, get client(){return client;},
    get results(){return results;}, get source(){return source;},
    supported,navigate,jump,compare:history.compare, dismiss(){results=undefined;},restart(){retry++;},
  };
}
export type Intelligence=ReturnType<typeof createIntelligence>;
