export interface Jdk {
  id: string;
  name: string;
  version: string;
  major_version: number;
  vendor: string;
  arch: string;
  path: string;
  source: "managed" | "imported";
  size_bytes: number;
  alias?: string | null;
  note?: string | null;
}

export interface MavenInstall {
  id: string;
  name: string;
  version: string;
  path: string;
  source: "managed" | "imported";
  size_bytes: number;
  alias?: string | null;
  note?: string | null;
}
export interface MavenCatalogEntry {
  version: string;
  archive: string;
  official_url: string;
  mirror_url: string;
  checksum_url: string;
  mirror_checksum_url: string;
  sha512: string | null;
}
export interface MavenProgress {
  stage: string;
  bytes: number;
  total: number | null;
  speed: number;
}
export interface MavenStaleReport {
  repository: string;
  file_count: number;
  total_bytes: number;
  sample_paths: string[];
}

export interface GradleInstall {
  id: string;
  name: string;
  version: string;
  path: string;
  source: "managed" | "imported";
  size_bytes: number;
  alias?: string | null;
  note?: string | null;
}
export interface GradleCatalogEntry {
  version: string;
  archive: string;
  official_url: string;
  mirror_url: string;
  checksum_url: string;
  mirror_checksum_url: string;
  sha256: string | null;
}
export interface GradleProgress {
  stage: string;
  bytes: number;
  total: number | null;
  speed: number;
}
export interface GradleCacheDir {
  name: string;
  path: string;
  size_bytes: number;
}

export interface ProjectInspection {
  path: string;
  name: string;
  build_system: "maven" | "gradle" | "unknown";
  recommended_major: number | null;
  recommendation_source: string | null;
  existing_version_file: string | null;
  wrapper_hint?: string | null;
  declared_maven?: string | null;
  declared_gradle?: string | null;
  wrapper_maven_version?: string | null;
  wrapper_gradle_version?: string | null;
}
export interface ProjectListItem {
  binding: { path: string; jdk_id: string; maven_id: string | null; gradle_id: string | null; tag?: string | null };
  inspection: ProjectInspection | null;
  directory_exists: boolean;
  bound_jdk: Jdk | null;
  recommendation_status: "matched" | "mismatch" | "missing_jdk" | null;
}

export interface Config {
  schema_version: number;
  revision: number;
  global_jdk_id: string | null;
  jdks_dir: string;
  sync_system_java_home: boolean;
  proxy: { enabled: boolean; url: string };
  jdks: Jdk[];
  projects: { path: string; jdk_id: string; maven_id: string | null; gradle_id: string | null; tag?: string | null }[];
  mavens: MavenInstall[];
  active_maven_id: string | null;
  mavens_dir: string | null;
  gradles: GradleInstall[];
  active_gradle_id: string | null;
  gradles_dir: string | null;
  theme: "system" | "light" | "dark";
  language: "system" | "zh-CN" | "en-US";
  close_to_tray: boolean;
  launch_at_login: boolean;
  last_environment_backup: string | null;
  current_link_warning: string | null;
}

export type Settings = Pick<Config, "jdks_dir" | "sync_system_java_home" | "proxy" | "theme" | "language" | "close_to_tray" | "launch_at_login">;
export type Page = "installed" | "projects" | "download" | "processes" | "buildtools" | "doctor" | "settings";

export interface JvmProcess {
  pid: number;
  displayName: string;
  commandLine: string;
  executablePath: string;
  memoryBytes: number;
  ports: number[];
  startedAt: string | null;
  jdkId: string | null;
  jdkName: string | null;
  xmx: string | null;
  xms: string | null;
  profile: string | null;
  serverPort: string | null;
}
export function settingsFromConfig(config: Config): Settings {
  return { jdks_dir: config.jdks_dir, sync_system_java_home: config.sync_system_java_home, proxy: { ...config.proxy }, theme: config.theme, language: config.language ?? "system", close_to_tray: config.close_to_tray, launch_at_login: config.launch_at_login };
}

export interface ScanReport { jdks: Jdk[]; warnings: string[] }
export interface CmdStatus { machine_path_conflicts: string[]; user_path_has_shims: boolean; cmd_autorun_installed: boolean; cmd_autorun_other_profile: string | null }
export interface PowerShellProfileStatus { edition: string; path: string; exists: boolean; installed: boolean; other_profile: string | null }
export interface PowerShellStatus { installed: boolean; profiles: PowerShellProfileStatus[]; error: string | null }
export type MirrorPreset = "official" | "aliyun" | "tencent" | "huawei" | "custom";
export interface MavenMirror {
  id: string;
  name: string | null;
  url: string;
  mirror_of: string;
  managed: boolean;
}
export interface MavenStatus {
  settings_path: string;
  settings_exists: boolean;
  preset: MirrorPreset;
  mirrors: MavenMirror[];
  local_repository: string;
  local_repository_text: string;
  local_repository_size: number | null;
  local_repository_error: string | null;
  mvn_path: string | null;
  mvn_version: string | null;
  mvn_error: string | null;
}
export interface MavenBackup {
  id: string;
  backup_path: string | null;
  original_exists: boolean;
}

export type GradleHomeSource = "environment" | "default";
export interface GradleBackup {
  id: string;
  backup_path: string | null;
  original_exists: boolean;
}
export interface GradleStatus {
  gradle_home: string;
  home_source: GradleHomeSource;
  init_script: string;
  script_exists: boolean;
  script_owned: boolean;
  preset: MirrorPreset;
  repositories: string[];
  caches_dir: string;
  caches_size: number | null;
  caches_error: string | null;
  gradle_path: string | null;
  gradle_version: string | null;
  gradle_error: string | null;
  backups: GradleBackup[];
}
export interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  has_update: boolean;
  release_url: string;
  published_at: string | null;
  notes_summary: string | null;
  recommended_asset: string | null;
}

export interface UnixProfileTargetStatus { shell: string; path: string; exists: boolean; installed: boolean; error: string | null }
export interface UnixStatus { supported: boolean; installed: boolean; targets: UnixProfileTargetStatus[]; receipt_present: boolean; error: string | null }
export interface TerminalStatus { platform: string; shims_dir: string; inherited_java: string | null; inherited_path_ready: boolean; cmd_connect_command: string | null; cmd: CmdStatus; powershell: PowerShellStatus; unix?: UnixStatus }

export interface CatalogQuery { version: number | null; lts: boolean; distribution: string | null }
export interface Package { id: string; distribution: string; java_version: string; major_version: number; architecture: string; operating_system: string; archive_type: string; filename: string; size: number; term_of_support: string; free_use_in_production: boolean }
export type DownloadStage = "metadata" | "downloading" | "verifying" | "extracting" | "installing" | "completed" | "cancelled" | "failed";
export interface DownloadProgress { job_id: string; package_id: string; sequence: number; stage: DownloadStage; bytes: number; total: number | null; speed: number; error: string | null }
export function isActiveJob(job: DownloadProgress): boolean { return !["completed", "failed", "cancelled"].includes(job.stage); }
export interface SnapshotPreview {
  items: { kind: string; key: string; label: string; status: "ready" | "missing" | "pending"; detail: string }[];
  missing_jdks: { major_version: number; vendor: string; version: string; arch: string; is_global: boolean }[];
  missing_mavens: { version: string; is_active: boolean }[];
  missing_gradles?: { version: string; is_active: boolean }[];
  download_majors: number[];
}
export interface SnapshotApplyResult {
  applied: string[];
  skipped: string[];
  config: Config;
}
export interface DoctorCheck {
  id: string;
  status: "passed" | "warning" | "error";
  title: string;
  detail: string;
  can_fix: boolean;
  title_key?: string;
  detail_key?: string;
  params?: Record<string, string>;
}
export interface MirrorProbeResult { preset: MirrorPreset; url: string; reachable: boolean; latency_ms: number | null; status_code: number | null; error: string | null }
export interface BackupEntry { name: string; path: string; size_bytes: number; modified_secs: number; kind?: string }
export interface BackupSummary { directory: string; count: number; total_bytes: number; entries: BackupEntry[] }
export interface DoctorReport { score: number; checks: DoctorCheck[]; backups: string[] }
