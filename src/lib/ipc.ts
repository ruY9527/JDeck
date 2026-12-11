import { invoke, isTauri } from "@tauri-apps/api/core";
import { t } from "@/i18n";
import type { Config, ScanReport, Settings, CatalogQuery, Package, DownloadProgress, DoctorReport, TerminalStatus, ProjectInspection, ProjectListItem, MavenStatus, MavenBackup, MirrorPreset, GradleStatus, UpdateCheckResult } from "./types";

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) throw new Error(t("ipc.desktopOnly"));
  return invoke<T>(command, args);
}

export const api = {
  loadConfig: () => call<Config>("load_config"),
  listProjects: () => call<ProjectListItem[]>("list_projects"),
  inspectProject: (path: string) => call<ProjectInspection>("inspect_project", { path }),
  bindProject: (path: string, jdkId: string, writeVersionFile: boolean) => call<Config>("bind_project", { path, jdkId, writeVersionFile }),
  unbindProject: (path: string, removeVersionFile: boolean) => call<Config>("unbind_project", { path, removeVersionFile }),
  openProjectDirectory: (path: string) => call<void>("open_project_directory", { path }),
  mavenStatus: () => call<MavenStatus>("maven_status"),
  updateMavenSettings: (preset: MirrorPreset | null, localRepository: string | null) => call<MavenStatus>("update_maven_settings", { preset, localRepository }),
  listMavenBackups: () => call<MavenBackup[]>("list_maven_backups"),
  restoreMavenBackup: (id: string) => call<MavenStatus>("restore_maven_backup", { id }),
  gradleStatus: () => call<GradleStatus>("gradle_status"),
  applyGradleMirror: (preset: MirrorPreset) => call<GradleStatus>("apply_gradle_mirror", { preset }),
  restoreGradleBackup: (id: string) => call<GradleStatus>("restore_gradle_backup", { id }),
  checkForUpdates: () => call<UpdateCheckResult>("check_for_updates"),
  cancelUpdateCheck: () => call<void>("cancel_update_check"),
  openExternalUrl: (url: string) => call<void>("open_external_url", { url }),
  terminalStatus: () => call<TerminalStatus>("terminal_status"),
  installCmdAutorun: (replaceOther = false) => call<TerminalStatus>("install_cmd_autorun", { replaceOther }),
  removeCmdAutorun: () => call<TerminalStatus>("remove_cmd_autorun"),
  installPowerShellProfile: (replaceOther = false) => call<TerminalStatus>("install_powershell_profile", { replaceOther }),
  removePowerShellProfile: () => call<TerminalStatus>("remove_powershell_profile"),
  openJavaTerminal: () => call<void>("open_java_terminal"),
  scan: () => call<ScanReport>("scan_jdks"),
  importJdk: (path: string) => call<Config>("import_jdk", { path }),
  activate: (id: string) => call<Config>("activate_jdk", { id }),
  saveSettings: (settings: Settings) => call<Config>("save_settings", { settings }),
  setupEnvironment: () => call<Config>("setup_environment"),
  removeJdk: (id: string) => call<Config>("remove_jdk", { id }),
  chooseDirectory: () => call<string | null>("choose_directory"),
  openDirectory: (id: string) => call<void>("open_jdk_directory", { id }),
  verifyJava: () => call<string>("verify_java"),
  quit: () => call<void>("quit_app"),
  searchPackages: (query: CatalogQuery) => call<Package[]>("search_packages", { query }),
  downloadJobs: () => call<DownloadProgress[]>("download_jobs"),
  startDownload: (packageId: string) => call<DownloadProgress>("start_download", { packageId }),
  cancelDownload: (jobId: string) => call<void>("cancel_download", { jobId }),
  doctor: () => call<DoctorReport>("doctor_report"),
  doctorFix: (id: string) => call<Config>("doctor_fix", { id }),
  restoreEnvironment: (backup: string) => call<Config>("restore_environment", { backup }),
};
