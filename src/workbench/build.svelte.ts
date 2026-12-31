import { saveSetting, setting } from "../services/settings.svelte";
import { buildApi, type BuildAction, type BuildConfig, type BuildTask, type CacheCheck, type LogLine, type LogPage } from "../services/build";
import type { EnvSnapshot } from "../services/workspace";
import type { Documents } from "./documents.svelte";
import type { Layout } from "./layout.svelte";

type ProjectBuilds = { active: string; configs: BuildConfig[] };
type BuildStore = { projects: Record<string, ProjectBuilds> };


function emptyConfig(): BuildConfig {
  return { name: "", env: "", app: "", board: "", dir: "", runner: "", extra_args: "", extra_conf: "", dtc_overlay: "" };
}

function normalizeLines(value: string | undefined) {
  return (value ?? "").split(/[\r\n;]+/).map(item => item.trim()).filter(Boolean).join("\n");
}

function normalizeArgs(value: string | undefined) {
  return (value ?? "").split(/\s+/).filter(Boolean).join("\n");
}

function normalizeConfig(input: BuildConfig): BuildConfig {
  return {
    name: input.name.trim(),
    env: input.env.trim(),
    app: input.app.trim().replaceAll("\\", "/"),
    board: input.board.trim(),
    dir: input.dir.trim().replaceAll("\\", "/"),
    runner: input.runner.trim(),
    extra_args: normalizeArgs(input.extra_args),
    extra_conf: normalizeLines(input.extra_conf),
    dtc_overlay: normalizeLines(input.dtc_overlay),
  };
}

function loadStore(): BuildStore {
  try {
    const parsed = setting("builds") as BuildStore;
    if (parsed && typeof parsed === "object" && parsed.projects && typeof parsed.projects === "object") {
      return parsed as BuildStore;
    }
  } catch { /* A corrupt session store should not block the workbench. */ }
  return { projects: {} };
}

function uniqueName(base: string, taken: Set<string>) {
  const clean = base.trim() || "新配置";
  if (!taken.has(clean)) return clean;
  for (let index = 2; index < 999; index++) {
    const candidate = `${clean} ${index}`;
    if (!taken.has(candidate)) return candidate;
  }
  return clean + " " + Date.now();
}

function actionLabel(action: BuildAction) {
  if (action === "pristine") return "Pristine 构建";
  if (action === "clean") return "清理";
  return "构建";
}

export function createBuild(deps: {
  docs: Documents;
  layout: Layout;
  notify: (message: string, error?: boolean) => void;
  askTrust: () => Promise<boolean>;
  debugging: () => boolean;
  getProject: () => { root: string } | null;
  currentEnv: () => string | undefined;
  matches: (name: string, snap: EnvSnapshot) => boolean;
  ensureSnapshot: (name: string, taskId?: string) => Promise<EnvSnapshot>;
  probeEnv: (name: string) => Promise<EnvSnapshot>;
}) {
  const store = loadStore();
  let projectRoot = $state("");
  let configs = $state.raw<BuildConfig[]>([]);
  let activeName = $state("");
  let running = $state(false);
  let requestId: string | undefined;
  let stopping = false;
  let generation = 0;
  let lastRevision = 0;
  let failure = $state("");
  let confirmation = $state.raw<BuildTask | null>(null);
  let answer: ((ok:boolean)=>void) | undefined;
  let compileLog = $state("");
  function confirmFlash(ok:boolean) {
    answer?.(ok);
    answer=undefined;
    confirmation=null;
  }
  let currentAction = $state<BuildAction | null>(null);
  let validating = $state(false);
  let probing = $state(false);
  let task = $state.raw<BuildTask | null>(null);
  let logs = $state.raw<LogLine[]>([]);
  let totalLines = $state(0);
  let validation = $state.raw<CacheCheck | null>(null);
  let snapshot = $state.raw<EnvSnapshot | null>(null);
  let fullLog = $state.raw<LogPage | null>(null);

  const current = $derived(configs.find(item => item.name === activeName) ?? configs[0]);

  // A configuration draft follows the project across editor tabs. Never run
  // a different saved configuration while the toolbar is showing edits.
  let draft = $state(emptyConfig());
  const edited = $derived(!!current && Object.keys(current).some(key =>
    draft[key as keyof BuildConfig] !== current[key as keyof BuildConfig]));
  function resetDraft() {
    draft = current ? { ...current } : emptyConfig();
  }

  function persist() {
    resetDraft();
    if (!projectRoot) return;
    store.projects[projectRoot] = { active: activeName, configs: [...configs] };
    void saveSetting("builds", store);
  }

  function invalidate() {
    generation++;
    snapshot = null;
    validation = null;
    failure = "";
    if (task?.flash_ready) task = {...task, flash_ready: false};
  }

  function loadProject(root: string | null) {
    invalidate();
    compileLog = "";
    projectRoot = root ?? "";
    task = null;
    logs = [];
    totalLines = 0;
    validation = null;
    snapshot = null;
    fullLog = null;
    if (!root) {
      configs = [];
      activeName = "";
      resetDraft();
      return;
    }
    const saved = store.projects[root];
    if (saved && Array.isArray(saved.configs) && saved.configs.length) {
      configs = saved.configs.map(item => normalizeConfig({ ...emptyConfig(), ...item }));
      activeName = configs.some(item => item.name === saved.active) ? saved.active : configs[0].name;
      resetDraft();
    } else {
      const initial: BuildConfig = {
        name: "默认配置",
        env: deps.currentEnv() ?? "",
        app: "",
        board: "",
        dir: "build/sylph_build",
        runner: "",
        extra_args: "",
        extra_conf: "",
        dtc_overlay: "",
      };
      configs = [initial];
      activeName = initial.name;
      persist();
    }
  }

  function select(name: string) {
    if (!configs.some(item => item.name === name)) return;
    activeName = name;
    invalidate();
    persist();
  }

  function saveConfig(input: BuildConfig, previousName?: string) {
    const next = normalizeConfig(input);
    if (!next.name) throw new Error("请填写构建配置名称");
    const previous = previousName && configs.some(item => item.name === previousName) ? previousName : activeName;
    if (configs.some(item => item.name === next.name && item.name !== previous)) {
      throw new Error("已有同名构建配置");
    }
    const index = configs.findIndex(item => item.name === previous);
    if (index >= 0) {
      configs = configs.map((item, i) => (i === index ? next : item));
    } else {
      configs = [...configs, next];
    }
    activeName = next.name;
    invalidate();
    persist();
    return next;
  }

  function addConfig() {
    const names = new Set(configs.map(item => item.name));
    const base = current;
    const next: BuildConfig = {
      name: uniqueName("新配置", names),
      env: base?.env || deps.currentEnv() || "",
      app: base?.app ?? "",
      board: base?.board ?? "",
      dir: base?.dir ? `${base.dir}_copy` : "build/sylph_build",
      runner: base?.runner ?? "",
      extra_args: base?.extra_args ?? "",
      extra_conf: base?.extra_conf ?? "",
      dtc_overlay: base?.dtc_overlay ?? "",
    };
    configs = [...configs, next];
    activeName = next.name;
    invalidate();
    persist();
    return next;
  }

  function copyConfig() {
    if (!current) return undefined;
    const names = new Set(configs.map(item => item.name));
    const next: BuildConfig = {
      ...current,
      name: uniqueName(`${current.name} 副本`, names),
    };
    configs = [...configs, next];
    activeName = next.name;
    invalidate();
    persist();
    return next;
  }

  function removeConfig() {
    if (!current) return;
    if (configs.length <= 1) throw new Error("至少保留一套构建配置；删除配置不会删除已有构建文件");
    configs = configs.filter(item => item.name !== current.name);
    activeName = configs[0].name;
    invalidate();
    persist();
  }

  async function probe() {
    if (!current || probing || running) return null;
    const ticket = generation;
    probing = true;
    try {
      const allowed = await deps.askTrust();
      if (!allowed) throw new Error("已取消工程信任，未执行工具探测");
      const result = await deps.probeEnv(current.env);
      if (ticket !== generation) return null;
      snapshot = result;
      deps.notify("环境探测完成 · " + result.id + (result.build_ok ? " · 可构建" : " · 构建未就绪"));
      return result;
    } finally {
      probing = false;
    }
  }

  async function validate() {
    if (!current || validating || running) return null;
    const ticket = generation;
    const cfg = current;
    validating = true;
    try {
      const allowed = await deps.askTrust();
      if (!allowed) throw new Error("已取消工程信任，未执行构建目录校验");
      const snap = await deps.ensureSnapshot(cfg.env);
      if (ticket !== generation) return null;
      snapshot = snap;
      const result = await buildApi.validate({ ...cfg }, snap.id);
      if (ticket !== generation) return null;
      validation = result;
      return result;
    } finally {
      validating = false;
    }
  }

  async function execute(action: BuildAction) {
    const cfg = current;
    if (!cfg || running) return;
    compileLog = "";
    stopping = false;
    running = true;
    lastRevision = deps.docs.revision;
    failure = "";
    fullLog = null;
    deps.layout.showOutput();
    currentAction = action;
    logs = [];
    totalLines = 0;
    task = null;
    validation = null;
    try {
      const allowed = await deps.askTrust();
      if (!allowed) throw new Error("已取消工程信任，未执行构建");
      requestId = await buildApi.begin();
      if (stopping) throw new Error("已取消");
      const snap = await deps.ensureSnapshot(cfg.env, requestId);
      if (stopping) throw new Error("已取消");
      if (current !== cfg || !deps.matches(cfg.env, snap)) throw new Error("配置已更改，请重试");
      snapshot = snap;
      if (!snap.build_ok) throw new Error("构建环境未就绪：" + snap.build_message);
      const collect = (batch: {lines: LogLine[]}) => {
        totalLines += batch.lines.length;
        logs = [...logs, ...batch.lines].slice(-4000);
      };
      const result = await buildApi.start(requestId, action, { ...cfg }, snap.id, collect);
      if (result.flash_ready && (lastRevision !== deps.docs.revision || deps.docs.unsaved.length || current !== cfg || !deps.matches(cfg.env, snap) || stopping)) {
        result.flash_ready = false;
        result.warnings.push("构建期间文档或配置发生变化，请重新构建");
      }
      task = result;
      if (action === "flash" && result.status === "succeeded") {
        if (!result.flash_ready) throw new Error(result.warnings.join(" · ") || "镜像或烧录工具未就绪，未调用 runner");
        const confirmed = await new Promise<boolean>(resolve => {
          answer = resolve;
          confirmation = result;
        });
        task = {...result, flash_ready:false};
        if (!confirmed || stopping) {
          failure = "已取消烧录，未写入设备";
          deps.notify(failure);
          return;
        }
        if (lastRevision !== deps.docs.revision || deps.docs.unsaved.length || cfg !== current || !deps.matches(cfg.env,snap)) {
          throw new Error("文档或环境已更改，请重新构建");
        }
        currentAction = "program";
        compileLog = result.log_path;
        logs = [];
        totalLines = 0;
        task = null;
        const flashed = await buildApi.start(requestId,"program",{...cfg},snap.id,collect);
        task = flashed;
        if (flashed.status === "succeeded") {
          deps.notify("烧录成功，待串口验证");
        } else {
          failure = "烧录失败 · 退出码 " + (flashed.exit_code ?? "未知") + "，请核对探针与设备状态";
          deps.notify(failure,true);
        }
        return;
      }
      const label = actionLabel(action);
      if (result.status === "succeeded") {
        const tail = action === "clean" ? "" : result.artifacts_ok ? " · 产物已核对" : " · 产物核验未通过";
        const warning = result.warnings.length ? ` · 提示 ${result.warnings.length} 条` : "";
        deps.notify(`${label}完成 · ${result.task_id} · 退出码 0${tail}${warning}`);
      } else if (result.status === "cancelled") {
        deps.notify(`${label}已取消 · ${result.task_id}`);
      } else {
        deps.notify(`${label}失败 · ${result.task_id} · 退出码 ${result.exit_code ?? "无"}`, true);
      }
      deps.layout.showOutput();
    } catch (error) {
      failure = stopping ? "构建已取消" : String(error);
      deps.notify(failure, !stopping);
    } finally {
      if (requestId) await buildApi.finish(requestId).catch(error => deps.notify(String(error), true));
      requestId = undefined;
      running = false;
      currentAction = null;
    }
  }

  function run(action: BuildAction) {
    if (deps.debugging()) return deps.notify("请先断开调试，再构建、清理或烧录", true);
    if (!deps.getProject()) {
      deps.notify("请先打开并信任一个本地工程", true);
      return;
    }
    if (running || action === "program") return;
    if (edited || validating || probing) {
      deps.docs.page("build");
      return;
    }
    if (!current) {
      deps.notify("请先创建构建配置", true);
      return;
    }
    if (deps.docs.unsaved.length) {
      deps.docs.requestBuild(() => {
        void execute(action);
      });
    } else {
      void execute(action);
    }
  }

  async function stop() {
    if (!running || currentAction === "program") return;
    if (confirmation) {confirmFlash(false);return;}
    try {
      stopping = true;
      if (requestId) await buildApi.cancel(requestId);
      deps.notify("已请求停止当前构建任务");
    } catch (error) {
      deps.notify("停止失败 · " + String(error), true);
    }
  }

  function clearLogs() {
    logs = [];
    totalLines = 0;
  }

  async function readFullLog(offset = 0) {
    if (!task) return null;
    try {
      const id = task.task_id;
      const page = await buildApi.readLog(id, offset);
      if (task?.task_id !== id) return null;
      fullLog = page;
      return fullLog;
    } catch (error) {
      deps.notify("读取日志失败 · " + String(error), true);
      return null;
    }
  }

  return {
    get draft() { return draft; },
    get edited() { return edited; },
    resetDraft, loadProject, select, saveConfig, addConfig, copyConfig, removeConfig,
    probe, validate, run, stop, clearLogs, readFullLog, confirmFlash,
    get confirmation() { return confirmation; },
    get compileLog() { return compileLog; },
    get programming() { return currentAction === "program"; },
    get projectRoot() { return projectRoot; },
    get configs() { return configs; },
    get current() { return current; },
    get running() { return running; },
    get currentAction() { return currentAction; },
    get validating() { return validating; },
    get probing() { return probing; },
    get failure() { return failure; },
    get task() {
      if (task?.flash_ready && (lastRevision !== deps.docs.revision || !snapshot || !deps.matches(task.config.env, snapshot))) return {...task, flash_ready: false};
      return task;
    },
    get logs() { return logs; },
    get totalLines() { return totalLines; },
    get validation() { return current && snapshot && deps.matches(current.env, snapshot) ? validation : null; },
    get snapshot() { return current && snapshot && deps.matches(current.env, snapshot) ? snapshot : null; },
    get fullLog() { return fullLog; },
    set fullLog(value: LogPage | null) { fullLog = value; },
  };
}

export type Build = ReturnType<typeof createBuild>;
