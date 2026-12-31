<script lang="ts">
  import {onDestroy,tick} from "svelte";
  import {listPorts,exportSerial,openSession,type Port,type Session} from "../services/sessions";
  import {RefreshCw,Download,Trash2} from "@lucide/svelte";

  let {visible}:{visible:boolean}=$props();
  let ports=$state.raw<Port[]>([]);
  let port=$state("");
  let baud=$state(115200);
  let text=$state("");
  let ending=$state("\r\n");
  let status=$state("请刷新并选择端口");
  let busy=$state(false);
  let active=$state.raw<Session>();
  let output:HTMLPreElement;
  let transcript=$state("");
  let received=$state(0);
  let clipped=$state(0);
  let follow=$state(true);
  let pending="";
  let timer:number|undefined;
  let disposed=false;
  let decoder=new TextDecoder();
  function flush(){
    window.clearTimeout(timer);timer=undefined;
    const value=transcript+pending;
    pending="";
    const discard=Math.max(0,value.length-1024*1024);
    clipped+=discard;
    transcript=value.slice(discard);
  }
  function append(data:string){
    pending+=data;
    if(timer===undefined)timer=window.setTimeout(flush,40);
  }
  function clear(){
    transcript="";pending="";clipped=0;received=0;decoder=new TextDecoder();
  }
  $effect(()=>{
    if(visible && follow && transcript)void tick().then(()=>output?.scrollTo(0,output.scrollHeight));
  });
  async function refresh(){
    busy=true;
    try{
      ports=await listPorts();
      if(!ports.some(p=>p.name===port))port="";
      status=ports.length?"已找到 "+ports.length+" 个端口":"未发现串口";
    }catch(e){status=String(e);}
    finally{busy=false;}
  }
  async function toggle(){
    busy=true;
    try{
      if(active){
        await active.close();active=undefined;append(decoder.decode());flush();status="已断开";return;
      }
      decoder=new TextDecoder();
      const device=openSession("serial",bytes=>{
        received+=bytes.length;
        append(decoder.decode(bytes,{stream:true}));
      },message=>{active=undefined;status=message;append(decoder.decode());flush();});
      active=device;
      await device.startSerial(port,baud);
      if(disposed) await device.close();
      else if(active)status=port+" 已连接";
    }catch(e){status=String(e);active=undefined;}
    finally{busy=false;}
  }
  async function send(){
    if(!active || !text)return;
    try{await active.send(text+ending);text="";}
    catch(e){status=String(e);}
  }
  async function save(){
    flush();
    try{
      const path=await exportSerial(transcript);
      if(path)status="已导出 "+path;
    }catch(e){status=String(e);}
  }
  onDestroy(()=>{disposed=true;window.clearTimeout(timer);void active?.close().catch(()=>{});});
</script>
<div class={["panel", {hidden:!visible}]}>
  <div class="bar">
    <button aria-label="刷新串口" title="刷新串口" disabled={busy||!!active} onclick={refresh}><RefreshCw size={14}/></button>
    <select aria-label="串口" bind:value={port} disabled={busy||!!active}>
      <option value="">选择端口</option>
      {#each ports as item}<option value={item.name}>{item.name} {item.label}</option>{/each}
    </select>
    <input aria-label="波特率" type="number" min="50" max="4000000" bind:value={baud} disabled={busy||!!active}/>
    <span title="8 数据位，无校验，1 停止位，无流控">8N1</span>
    <button class="action" disabled={busy||!port||!baud} onclick={toggle}>{active?"断开":"连接"}</button>
  </div>
  <div class="bar monitor">
    <span class="status" title={status} role="status">{status}</span>
    <span>RX {received} B</span>
    {#if clipped}<span class="warn" title="仅保留最近约 100 万字符，导出包含保留的文本">已截断 {clipped} 字符</span>{/if}
    <label><input type="checkbox" bind:checked={follow}/>跟随</label>
    <button aria-label="清空串口" title="清屏并重置接收计数" onclick={clear}><Trash2 size={14}/></button>
    <button aria-label="导出串口日志" title="导出当前接收文本" disabled={!transcript} onclick={save}><Download size={14}/></button>
  </div>
  <pre bind:this={output} aria-label="串口接收">{transcript.slice(-64000)}</pre>
  <form onsubmit={e=>{e.preventDefault();void send();}}>
    <input class="text" aria-label="发送文本" placeholder="输入 UTF-8 文本，按 Enter 发送" bind:value={text} disabled={!active || busy}/>
    <select aria-label="行尾" bind:value={ending}>
      <option value="">无行尾</option><option value={"\n"}>LF</option><option value={"\r"}>CR</option><option value={"\r\n"}>CRLF</option>
    </select>
    <button class="action" disabled={!active||busy||!text}>发送</button>
  </form>
</div>
<style>
  .panel{min-height:0;min-width:0;display:grid;container-type:inline-size;grid-template-columns:minmax(0,1fr);grid-template-rows:auto minmax(0,1fr) auto auto}
  .hidden{display:none}
  .bar,form{display:flex;white-space:nowrap;align-items:center;gap:6px;padding:4px 10px;font-size:12px;overflow-x:auto;background:var(--panel)}
  input,select{background:var(--canvas);border:1px solid var(--line);color:inherit;padding:3px 5px;font:inherit}
  input[type=number]{width:84px}select{max-width:180px}label{display:flex;align-items:center;gap:3px}
  button{display:flex;align-items:center;padding:4px 6px}button:hover:not(:disabled),.action{color:var(--accent)}.action{border:1px solid var(--line);background:var(--canvas)}
  span{color:var(--muted)}.warn{color:var(--error)}.status,.text{flex:1;min-width:80px;overflow:hidden;text-overflow:ellipsis}
  .bar:first-child{border-bottom:1px solid var(--line);padding-block:7px}
  .bar:first-child select{flex:0 1 180px;min-width:78px}
  .monitor{grid-row:3;border-top:1px solid var(--line)}
  .monitor label {color:var(--muted)}
  .action{background:var(--field);border-color:var(--border)}
  form{padding-bottom:9px}
  @container (max-width:550px) {
    .bar{flex-wrap:wrap}
    .bar:first-child select{flex:1;max-width:none}
    .status{flex-basis:100%;white-space:normal;overflow-wrap:anywhere}
    form input{width:0}
  }
  pre{grid-row:2;font:13px/1.65 var(--mono);margin:0;padding:6px 12px;white-space:pre-wrap;overflow-wrap:anywhere;user-select:text;overflow:auto}
</style>
