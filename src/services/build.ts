import { Channel, invoke } from "@tauri-apps/api/core";
import { logDirectory } from "./taskLogs";
import type { Scope } from "./workspace";

export type BuildAction = "build" | "pristine" | "clean" | "flash" | "program";

export type BuildConfig = {
  name: string;
  env: string;
  app: string;
  board: string;
  dir: string;
  runner: string;
  extra_args: string;
  extra_conf: string;
  dtc_overlay: string;
};

export type CacheCheck = {
  dir: string;
  exists: boolean;
  empty: boolean;
  cache_path: string | null;
  entries: Record<string, string>;
  messages: string[];
  ok: boolean;
  clean_allowed: boolean;
};

export type Diagnostic = {
  raw_path: string;
  line: number;
  column: number | null;
  severity: string;
  message: string;
  scope: Scope | null;
  relative: string | null;
};

export type ArtifactInfo = {
  path: string;
  bytes: number;
  sha256: string;
};

export type SectionStat = {
  name: string;
  size: number;
  kind: string;
};

export type ImageStats = {
  elf: ArtifactInfo | null;
  hex: ArtifactInfo | null;
  runner: string | null;
  flash_bytes: number | null;
  ram_bytes: number | null;
  sections: SectionStat[];
  notes: string[];
};

export type BuildTask = {
  task_id: string;
  action: BuildAction;
  config: BuildConfig;
  snapshot_id: string;
  status: "succeeded" | "failed" | "cancelled";
  exit_code: number | null;
  started_at: number;
  finished_at: number;
  cwd: string;
  exe: string;
  args: string[];
  log_path: string;
  evidence_complete: boolean;
  lines_total: number;
  warnings: string[];
  diagnostics: Diagnostic[];
  cache: CacheCheck;
  artifacts: ImageStats;
  artifacts_ok: boolean;
  flash_ready: boolean;
};

export type LogLine = {
  seq: number;
  stream: "stdout" | "stderr";
  text: string;
  diag: Diagnostic | null;
};

export type LogBatch = { lines: LogLine[] };

export type LogPage = {text: string; offset: number; next: number | null; size: number};

export const buildApi = {
  validate: (config: BuildConfig, snapshotId: string) =>
    invoke<CacheCheck>("validate_build_config", { config, snapshotId }),
  begin: () => invoke<string>("begin_build", { logDirectory: logDirectory() }),
  finish: (taskId: string) => invoke<void>("finish_build", { taskId }),
  start: (
    taskId: string,
    action: BuildAction,
    config: BuildConfig,
    snapshotId: string,
    onBatch: (batch: LogBatch) => void,
  ) => {
    const progress = new Channel<LogBatch>();
    progress.onmessage = onBatch;
    return invoke<BuildTask>("start_build", {
      request: {task_id: taskId, action, config},
      snapshotId,
      progress,
    });
  },
  cancel: (taskId: string) => invoke<void>("cancel_build", { taskId }),
  readLog: (taskId: string, offset: number) => invoke<LogPage>("read_build_log", { taskId, offset }),
};
