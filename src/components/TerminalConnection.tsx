import { useEffect, useState } from "react";
import { CheckCircle2, Copy, Link2, TerminalSquare, TriangleAlert } from "lucide-react";
import { Button } from "@/components/ui/button";
import { useI18n } from "@/i18n";
import { api } from "@/lib/ipc";
import type { TerminalStatus } from "@/lib/types";
import { useDeck } from "@/stores/deck";

export function TerminalConnection() {
  const { config, setError } = useDeck();
  const { t } = useI18n();
  const [status, setStatus] = useState<TerminalStatus | null>(null);
  const [opening, setOpening] = useState(false);
  const [busy, setBusy] = useState<"cmd" | "powershell" | "unix" | null>(null);
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    let closed = false;
    void api.terminalStatus()
      .then((value) => { if (!closed) setStatus(value); })
      .catch((error: unknown) => { if (!closed) setError(String(error)); });
    return () => { closed = true; };
  }, [config?.revision, setError]);

  if (!status) return null;

  async function run(kind: "cmd" | "powershell" | "unix", action: () => Promise<TerminalStatus>) {
    setBusy(kind);
    try { setStatus(await action()); }
    catch (error) { setError(String(error)); }
    finally { setBusy(null); }
  }

  if (status.platform !== "windows") {
    const unix = status.unix;
    if (!unix || !unix.supported) return null;
    return <section className="panel mb-6 space-y-4" aria-label={t("terminal.aria")}>
      <div>
        <h2 className="flex items-center gap-2"><TerminalSquare className="size-4 text-primary" />{t("terminal.unix.title")}</h2>
        <p className="hint mt-1">{t("terminal.unix.hint")}</p>
      </div>
      {unix.error && <p role="alert" className="rounded-md border border-destructive/40 p-3 text-sm text-destructive">{unix.error}</p>}
      <ul className="space-y-2 text-sm">
        {unix.targets.map((target) => <li key={target.path} className="rounded-md bg-muted/40 p-3">
          <div className="flex items-center justify-between gap-3">
            <span className="font-medium">{target.shell}</span>
            <span className={`badge ${target.installed ? "bg-emerald-500/15 text-emerald-600" : "text-muted-foreground"}`}>{target.installed ? t("terminal.ps.connected") : t("terminal.ps.notConnected")}</span>
          </div>
          <p className="mt-1 break-all text-xs text-muted-foreground">{target.path}</p>
          {target.error && <p className="mt-1 text-xs text-destructive">{target.error}</p>}
        </li>)}
      </ul>
      <div className="flex flex-wrap gap-2">
        {!unix.installed && <Button disabled={busy !== null || !config?.global_jdk_id} onClick={() => void run("unix", () => api.installUnixProfile())}>
          <Link2 />{busy === "unix" ? t("terminal.ps.installing") : t("terminal.unix.install")}
        </Button>}
        {unix.installed && <Button variant="outline" disabled={busy !== null} onClick={() => void run("unix", () => api.removeUnixProfile())}>
          <Link2 />{busy === "unix" ? t("terminal.ps.uninstalling") : t("terminal.unix.uninstall")}
        </Button>}
      </div>
    </section>;
  }

  const cmd = status.cmd;
  const powershell = status.powershell;
  const conflicts = cmd?.machine_path_conflicts ?? [];
  const installed = !!cmd?.cmd_autorun_installed;
  const other = cmd?.cmd_autorun_other_profile ?? null;
  const psOther = powershell.profiles.some((profile) => profile.other_profile);
  const psAny = powershell.profiles.some((profile) => profile.installed);

  return <section className="panel mb-6 space-y-4" aria-label={t("terminal.aria")}>
    <div>
      <h2 className="flex items-center gap-2"><TerminalSquare className="size-4 text-primary" />{t("terminal.title")}</h2>
      <p className="hint mt-1">{t("terminal.hint")}</p>
    </div>

    <div className="grid gap-4 xl:grid-cols-2">
      <section className="rounded-lg border border-border p-4 space-y-3" aria-label="CMD">
        <h3 className="font-semibold">{t("terminal.cmd.title")}</h3>
        {conflicts.length > 0 && !installed && <>
          <div className="rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-sm leading-6 text-amber-700 dark:text-amber-300">
            <p className="flex items-center gap-2 font-medium"><TriangleAlert className="size-4" />{t("terminal.cmd.conflictTitle")}</p>
            <ul className="mt-1 list-inside list-disc break-all">{conflicts.map((path) => <li key={path}>{path}</li>)}</ul>
          </div>
          {!other && <Button disabled={busy !== null || !config?.global_jdk_id} onClick={() => void run("cmd", () => api.installCmdAutorun(false))}>
            <Link2 />{busy === "cmd" ? t("terminal.cmd.installing") : t("terminal.cmd.install")}
          </Button>}
        </>}
        {installed && <>
          <p className="flex items-start gap-2 text-sm text-emerald-700 dark:text-emerald-400"><CheckCircle2 className="mt-0.5 size-4 shrink-0" />{t("terminal.cmd.installed")}</p>
          <Button variant="outline" disabled={busy !== null} onClick={() => void run("cmd", () => api.removeCmdAutorun())}><Link2 />{busy === "cmd" ? t("terminal.cmd.uninstalling") : t("terminal.cmd.uninstall")}</Button>
        </>}
        {other && !installed && <>
          <p className="rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-sm text-amber-700 dark:text-amber-300">{t("terminal.cmd.otherProfile", { path: other })}</p>
          <Button variant="outline" disabled={busy !== null || !config?.global_jdk_id} onClick={() => void run("cmd", () => api.installCmdAutorun(true))}><Link2 />{t("terminal.cmd.updateTarget")}</Button>
        </>}
        {!conflicts.length && !installed && !other && <>
          <p className="hint">{t("terminal.cmd.noConflict")}</p>
          <Button variant="outline" disabled={busy !== null || !config?.global_jdk_id} onClick={() => void run("cmd", () => api.installCmdAutorun(false))}><Link2 />{t("terminal.cmd.manualInstall")}</Button>
        </>}
      </section>

      <section className="rounded-lg border border-border p-4 space-y-3" aria-label="PowerShell">
        <h3 className="font-semibold">{t("terminal.ps.title")}</h3>
        {powershell.error && <p role="alert" className="rounded-md border border-destructive/40 p-3 text-sm text-destructive">{powershell.error}</p>}
        <ul className="space-y-2 text-sm">
          {powershell.profiles.map((profile) => <li key={profile.path} className="rounded-md bg-muted/40 p-3">
            <div className="flex items-center justify-between gap-3">
              <span>{profile.edition}</span>
              <span className={`badge ${profile.installed ? "bg-emerald-500/15 text-emerald-600" : "text-muted-foreground"}`}>{profile.installed ? t("terminal.ps.connected") : t("terminal.ps.notConnected")}</span>
            </div>
            <p className="mt-1 break-all text-xs text-muted-foreground">{profile.path}</p>
            {profile.other_profile && <p className="mt-1 text-xs text-amber-600">{t("terminal.ps.pointsTo", { path: profile.other_profile })}</p>}
          </li>)}
        </ul>
        <p className="hint">{t("terminal.ps.hint")}</p>
        <div className="flex flex-wrap gap-2">
          {!powershell.installed && <Button disabled={busy !== null || !config?.global_jdk_id || !!powershell.error} onClick={() => void run("powershell", () => api.installPowerShellProfile(psOther))}>
            <Link2 />{busy === "powershell" ? t("terminal.ps.installing") : psOther ? t("terminal.ps.update") : t("terminal.ps.install")}
          </Button>}
          {psAny && <Button variant="outline" disabled={busy !== null} onClick={() => void run("powershell", () => api.removePowerShellProfile())}><Link2 />{busy === "powershell" ? t("terminal.ps.uninstalling") : t("terminal.ps.uninstall")}</Button>}
        </div>
      </section>
    </div>

    <p className="hint break-all">{t("terminal.inherited", { java: status.inherited_java ?? t("terminal.inheritedMissing"), status: status.inherited_path_ready ? t("terminal.pathReady") : t("terminal.pathNotReady") })}</p>
    <div className="flex flex-wrap gap-2">
      <Button variant="outline" disabled={!config?.global_jdk_id || opening} onClick={async () => { setOpening(true); try { await api.openJavaTerminal(); } catch (error) { setError(String(error)); } finally { setOpening(false); } }}><TerminalSquare />{opening ? t("terminal.opening") : t("terminal.open")}</Button>
      {status.cmd_connect_command && <Button variant="outline" onClick={async () => { try { await navigator.clipboard.writeText(status.cmd_connect_command!); setCopied(true); } catch (error) { setError(String(error)); } }}><Copy />{copied ? t("terminal.copiedConnect") : t("terminal.copyConnect")}</Button>}
    </div>
    {copied && <p role="status" className="hint">{t("terminal.copiedHint")}</p>}
  </section>;
}
