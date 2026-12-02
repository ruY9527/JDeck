import { isActiveJob, type Config, type DownloadProgress } from "./types.ts";

export function newestConfig(current: Config | null, incoming: Config): Config {
  return current && current.revision > incoming.revision ? current : incoming;
}

// Invoke responses, initial snapshots and live events can arrive in any order.
export function mergeProgress(jobs: Record<string, DownloadProgress>, incoming: DownloadProgress): Record<string, DownloadProgress> {
  const current = jobs[incoming.job_id];
  if (current && (current.sequence >= incoming.sequence || !isActiveJob(current))) return jobs;
  const merged = { ...jobs, [incoming.job_id]: incoming };
  const finished = Object.values(merged).filter((job) => !isActiveJob(job));
  for (const job of finished.slice(0, Math.max(0, finished.length - 50))) delete merged[job.job_id];
  return merged;
}
