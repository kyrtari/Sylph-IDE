import { Channel, invoke } from "@tauri-apps/api/core";
import type { Context } from "./language";

export type Breakpoint = {path:string; line:number; number?:string};
export type Frame = {level:number; func:string; path:string; line:number; address:string};
export type Register = {name:string; value:string};
export type Motion = "continue" | "pause" | "next" | "step" | "finish";
export type Action = {kind:Motion} | ({kind:"add"} & Breakpoint) | {kind:"remove"; number:string};
export type DebugEvent =
  | {kind:"running"} | {kind:"stopped";reason:string}
  | {kind:"stack"; frames:Frame[]} | {kind:"registers";registers:Register[]}
  | ({kind:"added";number:string} & Breakpoint) | {kind:"removed";number:string}
  | {kind:"error" | "closed" | "log";message:string};

export const debuggerApi = {
  start(id:string, context:Context, port:number, receive:(event:DebugEvent)=>void) {
    const channel = new Channel<DebugEvent>();
    channel.onmessage = receive;
    return invoke<void>("start_debug", {id, context, port, channel});
  },
  action:(id:string, action:Action)=>invoke<void>("debug_action",{id,action}),
  stop:(id:string)=>invoke<string>("stop_debug",{id}),
};
