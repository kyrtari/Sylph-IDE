import { inspect, type Context } from "../services/language";

export type SymbolInfo = { type?:string; prompt?:string; value?:string };
type Definitions = Record<string, [string, string]>;
const common = [
  "GPIO","ADC","PWM","SPI","I2C","CAN","CAN_FD_MODE","SERIAL","UART_INTERRUPT_DRIVEN",
  "UART_ASYNC_API","UART_CONSOLE","CONSOLE","PRINTK","LOG","LOG_BACKEND_UART","LOG_MODE_IMMEDIATE",
  "SHELL","SHELL_BACKEND_SERIAL","ASSERT","DEBUG","DEBUG_OPTIMIZATIONS","DEBUG_THREAD_INFO",
  "THREAD_NAME","MULTITHREADING","STACK_SENTINEL","FPU","NEWLIB_LIBC","REBOOT","WATCHDOG",
  "FLASH","FLASH_MAP","NVS","SETTINGS","FILE_SYSTEM","SENSOR","NETWORKING","NET_IPV4",
  "NET_IPV6","BT","BT_PERIPHERAL","BT_CENTRAL","USB_DEVICE_STACK","PM","PM_DEVICE","BOOTLOADER_MCUBOOT",
];
const integers = [
  "MAIN_STACK_SIZE","SYSTEM_WORKQUEUE_STACK_SIZE","ISR_STACK_SIZE","HEAP_MEM_POOL_SIZE",
  "LOG_DEFAULT_LEVEL","LOG_BUFFER_SIZE","SYS_CLOCK_TICKS_PER_SEC","NUM_PREEMPT_PRIORITIES",
];

function defaults() {
  const symbols=new Map<string,SymbolInfo>();
  for (const name of common) symbols.set(name,{type:"bool"});
  for (const name of integers) symbols.set(name,{type:"int"});
  symbols.set("BT_DEVICE_NAME",{type:"string"});
  return symbols;
}

function mergeConfig(symbols:Map<string,SymbolInfo>, text:string) {
  for (const row of text.split(/\r?\n/)) {
    const match=/^(?:# )?CONFIG_(\w+)(?:=(.*)| is not set)$/.exec(row);
    if (!match) continue;
    const [,name,value="n"]=match;
    const type=/^[yn]$/.test(value) ? "bool" : value.startsWith('"') ? "string" :
      value.startsWith("0x") ? "hex" : /^-?\d+$/.test(value) ? "int" : undefined;
    // Don't echo arbitrary string values (e.g. credentials) into the suggestion list.
    symbols.set(name,{...symbols.get(name),type,value:type==="string" ? undefined : value.slice(0,32)});
  }
}

// Bound to one active build, with no filesystem work until a relevant project tab is shown.
export function createCatalog() {
  let current:Context|undefined;
  let config:Promise<void>|undefined, cache:Promise<void>|undefined, definitions:Promise<void>|undefined;
  let symbols=defaults();
  let variables:string[]=[];
  function activate(ctx:Context|undefined, mode?:string) {
    if (ctx!==current) {
      current=ctx;
      config=cache=definitions=undefined;
      symbols=defaults();
      variables=[];
    }
    if (!ctx || (mode!=="cmake" && mode!=="kconfig")) return;
    const target=symbols;
    // A missing or incompatible build must leave the offline providers usable.
    config ??= inspect<string>(ctx,"kconfig").then(text=>mergeConfig(target,text)).catch(()=>{});
    if (mode==="cmake") {
      cache ??= inspect<string[]>(ctx,"cmakeVariables").then(names=>{
        if (target===symbols) variables=names;
      }).catch(()=>{});
    } else {
      definitions ??= inspect<Definitions>(ctx,"kconfigDefinitions").then(map=>{
        if (target!==symbols) return;
        for (const [name,[type,prompt]] of Object.entries(map))
          target.set(name,{...target.get(name),type,prompt});
      }).catch(()=>{});
    }
  }
  return {activate, get symbols(){return symbols;}, get variables(){return variables;},
    get definitions(){return definitions;},
    get context(){return current;}, ready:()=>Promise.all([config,cache])};
}
