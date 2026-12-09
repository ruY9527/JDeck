import { create } from "zustand";
import { api } from "@/lib/ipc";
import { type Config, type Page, type Settings, type DownloadProgress } from "@/lib/types";
import { mergeProgress, newestConfig } from "@/lib/sync";

interface DeckState {
  config: Config | null;
  page: Page;
  busy: boolean;
  error: string | null;
  downloadMajor: number | null;
  warnings: string[];
  jobs: Record<string,DownloadProgress>;
  acceptProgress: (progress: DownloadProgress) => void;
  startDownload: (id: string) => Promise<void>;
  cancelDownload: (id: string) => Promise<void>;
  setPage: (page: Page) => void;
  openDownload: (major: number) => void;
  consumeDownloadMajor: () => void;
  setError: (error: string | null) => void;
  acceptConfig: (config: Config) => void;
  refresh: () => Promise<void>;
  importJdk: (path: string) => Promise<boolean>;
  activate: (id: string) => Promise<boolean>;
  saveSettings: (settings: Settings) => Promise<boolean>;
  setupEnvironment: () => Promise<boolean>;
  removeJdk: (id: string) => Promise<boolean>;
  chooseDirectory: () => Promise<string | undefined>;
  openDirectory: (id: string) => Promise<void>;
  verifyJava: () => Promise<string | undefined>;
}

async function task<T>(operation: () => Promise<T>): Promise<T | undefined> {
  if (useDeck.getState().busy) return undefined;
  useDeck.setState({ busy: true, error: null });
  try { return await operation(); }
  catch (error) { useDeck.setState({ error: String(error) }); return undefined; }
  finally { useDeck.setState({ busy: false }); }
}
async function mutation(operation: () => Promise<Config>): Promise<boolean> {
  const result = await task(operation);
  if (!result) return false;
  useDeck.getState().acceptConfig(result);
  return true;
}

export const useDeck = create<DeckState>((set, get) => ({
  config: null, page: "installed", busy: false, error: null, downloadMajor: null, warnings: [], jobs: {},
  acceptProgress: (progress) => set((state) => ({ jobs: mergeProgress(state.jobs, progress) })),
  startDownload: async (id) => {
    try {
      const progress = await api.startDownload(id);
      // A fast failure/completion event can arrive before the invoke response.
      get().acceptProgress(progress);
    } catch (error) { set({ error: String(error) }); }
  },
  cancelDownload: async (id) => { try { await api.cancelDownload(id); } catch (error) { set({ error: String(error) }); } },
  setPage: (page) => set({ page }),
  openDownload: (major) => set({ page: "download", downloadMajor: major, error: null }),
  consumeDownloadMajor: () => set({ downloadMajor: null }),
  setError: (error) => set({ error }),
  acceptConfig: (config) => set((state) => ({ config: newestConfig(state.config, config) })),
  refresh: async () => {
    await task(async () => {
      get().acceptConfig(await api.loadConfig());
      const jobs = await api.downloadJobs();
      for (const job of jobs) get().acceptProgress(job);
      const report = await api.scan();
      get().acceptConfig(await api.loadConfig());
      set({ warnings: report.warnings });
    });
  },
  importJdk: (path) => mutation(() => api.importJdk(path)),
  activate: (id) => mutation(() => api.activate(id)),
  saveSettings: (settings) => mutation(() => api.saveSettings(settings)),
  setupEnvironment: () => mutation(api.setupEnvironment),
  removeJdk: (id) => mutation(() => api.removeJdk(id)),
  chooseDirectory: async () => (await task(api.chooseDirectory)) ?? undefined,
  openDirectory: async (id) => { await task(() => api.openDirectory(id)); },
  verifyJava: () => task(api.verifyJava),
}));
