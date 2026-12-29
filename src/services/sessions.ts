import { Channel, invoke } from "@tauri-apps/api/core";

type Kind = "terminal" | "serial";
export type Port = { name:string; label:string };
type Event = {kind:"data"; bytes:number[]} | {kind:"exit"; message:string};

export function openSession(kind:Kind, onBytes:(data:Uint8Array)=>void, onExit:(message:string)=>void) {
  const id=crypto.randomUUID();
  const progress=new Channel<Event>();
  let alive=true;
  progress.onmessage=event=>{
    if(!alive) return;
    if(event.kind==="data") onBytes(Uint8Array.from(event.bytes));
    else { alive=false; onExit(event.message); }
  };
  return {
    startTerminal: (root:string,cols:number,rows:number,snapshot?:string) =>
      invoke<void>("open_terminal",{options:{id,root,cols,rows,snapshot},progress}),
    startSerial: (port:string,baud:number)=>invoke<void>("open_serial",{id,port,baud,progress}),
    send: (text:string)=>invoke<void>("session_input",{kind,id,text}),
    resize: (cols:number,rows:number)=>invoke<void>("terminal_size",{id,cols,rows}),
    async close(){
      alive=false;
      await invoke<void>("close_session",{kind,id});
    }
  };
}
export type Session=ReturnType<typeof openSession>;
export const listPorts=()=>invoke<Port[]>("serial_ports");
export const exportSerial=(text:string)=>invoke<string|null>("export_serial",{text});
