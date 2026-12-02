import { invoke, isTauri } from "@tauri-apps/api/core";
import type { Config, ScanReport, Settings, CatalogQuery, Package, DownloadProgress, DoctorReport, TerminalStatus } from "./types";

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauri()) throw new Error("请打开 JDeck 桌面应用使用本地 Java 管理功能。");
  return invoke<T>(command, args);
}

export const api = {
  loadConfig: () => call<Config>("load_config"),
  terminalStatus: () => call<TerminalStatus>("terminal_status"),
  installCmdAutorun: (replaceOther = false) => call<TerminalStatus>("install_cmd_autorun", { replaceOther }),
  removeCmdAutorun: () => call<TerminalStatus>("remove_cmd_autorun"),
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
