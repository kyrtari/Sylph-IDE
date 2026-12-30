import { editor, languages, MarkerSeverity, Range, type IDisposable } from "monaco-editor/editor";
import { hoverText, relativeUri, uriOf, type CompletionList, type Hover, type Language, type Span } from "../services/language";
import type { EditorFile } from "../workbench/sample";

type Model=editor.ITextModel;
function range(span:Span){
  return new Range(span.start.line+1,span.start.character+1,span.end.line+1,span.end.character+1);
}
const severity=[MarkerSeverity.Info,MarkerSeverity.Error,MarkerSeverity.Warning,MarkerSeverity.Info,MarkerSeverity.Hint];
const kinds=languages.CompletionItemKind;
const symbols=[kinds.Text,kinds.Text,kinds.Method,kinds.Function,kinds.Constructor,kinds.Field,kinds.Variable,kinds.Class,kinds.Interface,kinds.Module,kinds.Property,kinds.Unit,kinds.Value,kinds.Enum,kinds.Keyword];

export function bindSemantic(client:Language){
  const models=new Map<Model,{uri:string;file:EditorFile;listener:IDisposable}>();
  const bindings:IDisposable[]=[];
  function params(model:Model,pos:{lineNumber:number;column:number}){
    return {textDocument:{uri:models.get(model)!.uri},position:{line:pos.lineNumber-1,character:pos.column-1}};
  }
  for(const language of ["c","cpp"]){
    bindings.push(languages.registerCompletionItemProvider(language,{
      triggerCharacters:[".",">",":"],
      async provideCompletionItems(model,position,_,token){
        if(!models.has(model))return;
        const version=model.getVersionId();
        const reply=await client.request<CompletionList>("textDocument/completion",params(model,position));
        if (!reply || token.isCancellationRequested || model.isDisposed() || model.getVersionId()!==version)return;
        const word=model.getWordUntilPosition(position);
        const fallback=new Range(position.lineNumber,word.startColumn,position.lineNumber,word.endColumn);
        return {incomplete:reply.isIncomplete,suggestions:reply.items.map(item=>({
          label:item.label.trim(),detail:item.detail,filterText:item.filterText,sortText:item.sortText,
          kind:symbols[item.kind??0]??kinds.Text,
          insertText:item.textEdit?.newText??item.insertText??item.label.trim(),
          range:item.textEdit?.range?range(item.textEdit.range):fallback,
        }))};
      },
    }),languages.registerHoverProvider(language,{
      async provideHover(model,position,token){
        if(!models.has(model))return;
        const text=hoverText(await client.request<Hover>("textDocument/hover",params(model,position)));
        if (!text || token.isCancellationRequested)return;
        return {contents:[{value:"\x60\x60\x60cpp\n"+text.replaceAll("\x60\x60\x60","")+"\n\x60\x60\x60"}]};
      }
    }));
  }
  client.diagnostics=report=>{
    for(const [model,{file}] of models){
      if(relativeUri(report.uri,file.scope!.root)?.toLowerCase()!==file.relative?.toLowerCase())continue;
      if(report.version!=null && report.version!==model.getVersionId())continue;
      editor.setModelMarkers(model,"clangd",report.diagnostics.map(d=>({
        message:d.message,source:"clangd",severity:severity[d.severity??1]??MarkerSeverity.Info,...range(d.range)
      })));
    }
  };
  function add(file:EditorFile,model:Model){
    const uri=uriOf(file);
    client.notify("textDocument/didOpen",{textDocument:{uri,languageId:file.mode,version:model.getVersionId(),text:model.getValue()}});
    const listener=model.onDidChangeContent(event=>{
      editor.setModelMarkers(model,"clangd",[]);
      const contentChanges=event.isFlush || event.isEolChange || event.isUndoing || event.isRedoing ? [{text:model.getValue()}] :
        event.changes.map(({range:r,text})=>({text,range:{
          start:{line:r.startLineNumber-1,character:r.startColumn-1},end:{line:r.endLineNumber-1,character:r.endColumn-1}
        }}));
      client.notify("textDocument/didChange",{textDocument:{uri,version:event.versionId},contentChanges});
    });
    models.set(model,{uri,file,listener});
  }
  function remove(model:Model){
    const info=models.get(model);
    if(!info)return;
    info.listener.dispose();
    models.delete(model);
    editor.setModelMarkers(model,"clangd",[]);
    client.notify("textDocument/didClose",{textDocument:{uri:info.uri}});
  }
  return {add,remove,dispose(){
    client.diagnostics=undefined;
    for(const model of models.keys())remove(model);
    for(const b of bindings)b.dispose();
  }};
}
