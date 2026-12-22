import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useInvoke, invalidateCache } from "../../hooks/use-invoke";
import { useToast } from "../../components/ui/Toast";
import { useConfirm } from "../../components/ui/ConfirmDialog";
import { ActionButton } from "../../components/ui/ActionButton";
import { Badge } from "../../components/ui/Badge";
import { GuardCard } from "./MachinePlanGuard";
import { describeError } from "../../lib/helpers";
import type { ApplicationView, MachinePlanView, ResultatView, SuiviGarde } from "../../lib/types";

function folderName(path: string): string {
  return path.split("\\").pop() ?? path;
}

function HistoryCard({ historyKey, onChanged }: { historyKey: number; onChanged: () => void }) {
  const { data, refresh } = useInvoke<ApplicationView[]>("list_plan_applications");
  useEffect(() => {
    if (historyKey > 0) {
      invalidateCache("list_plan_applications");
      refresh();
    }
  }, [historyKey, refresh]);
  const [busy, setBusy] = useState<string | null>(null);
  const toast = useToast();
  const confirm = useConfirm();

  const revert = async (a: ApplicationView) => {
    const ok = await confirm({
      title: "Revenir à avant",
      message: `Remettre l'état d'avant l'application ${folderName(a.dossier)} (${a.faites} opération(s)). Une appli désinstallée ouvre sa page du Store.`,
      confirmLabel: "Revenir à avant",
      variant: "warning",
    });
    if (!ok) return;
    setBusy(a.dossier);
    try {
      const r = await invoke<ResultatView>("revert_plan_application", { instantane: a.instantane });
      if (r.erreurs > 0) toast.warning(`Retour partiel : ${r.erreurs} erreur(s), détail dans le journal.`);
      else toast.success("Tout est revenu comme avant.");
    } catch (e) {
      toast.error(`Erreur : ${describeError(e)}`);
    } finally {
      setBusy(null);
      onChanged();
    }
  };

  const items = (data ?? []).slice(0, 6);
  return (
    <div className="bg-bg-card border border-border rounded-lg p-4 theme-card">
      <h2 className="text-sm font-semibold text-fg-primary mb-2">Applications</h2>
      {items.length === 0 && <p className="text-xs text-fg-muted">Aucune application pour l'instant.</p>}
      <ul className="space-y-2">
        {items.map((a) => (
          <li key={a.dossier} className="flex items-center justify-between gap-2 text-xs">
            <span className="text-fg-dim truncate">{folderName(a.dossier)} · {a.faites} faites</span>
            {a.annule ? (
              <Badge>annulée</Badge>
            ) : (
              <ActionButton requiresAdmin loading={busy === a.dossier} disabled={a.faites === 0} onClick={() => void revert(a)}>
                Revenir à avant
              </ActionButton>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}

function PublishCard() {
  const { data, refresh } = useInvoke<boolean>("get_state_publication");
  const [busy, setBusy] = useState(false);
  const toast = useToast();

  const toggle = async (active: boolean) => {
    setBusy(true);
    try {
      const note = await invoke<string | null>("set_state_publication", { active });
      if (note) toast.warning(note);
      toast.success(active ? "État publié pour les outils de supervision" : "Publication coupée, fichier d'état retiré");
    } catch (e) {
      toast.error(`Erreur : ${describeError(e)}`);
    } finally {
      setBusy(false);
      invalidateCache("get_state_publication");
      refresh();
    }
  };

  return (
    <div className="bg-bg-card border border-border rounded-lg p-4 theme-card">
      <label className="flex items-start gap-3 cursor-pointer">
        <input
          type="checkbox"
          checked={data ?? true}
          disabled={busy || data === null}
          onChange={(e) => void toggle(e.target.checked)}
          className="mt-1 h-4 w-4 accent-accent shrink-0"
        />
        <span>
          <span className="block text-sm font-semibold text-fg-primary">Publier l'état</span>
          <span className="block text-xs text-fg-dim">
            Un résumé sans donnée identifiante (réglages en place, dérives, garde) dans %LOCALAPPDATA%\Wintyx\etat.json, pour un outil de supervision ou un script.
          </span>
        </span>
      </label>
    </div>
  );
}

interface MachinePlanSideProps {
  plan: MachinePlanView;
  suivi: SuiviGarde | null;
  historyKey: number;
  onChanged: () => void;
  onTrackingChanged: () => void;
}

export function MachinePlanSide({ plan, suivi, historyKey, onChanged, onTrackingChanged }: MachinePlanSideProps) {
  return (
    <aside className="space-y-4 sticky top-0">
      <GuardCard suivi={suivi} onTrackingChanged={onTrackingChanged} onSystemChanged={onChanged} />
      <PublishCard />
      <HistoryCard historyKey={historyKey} onChanged={onChanged} />
      {plan.nonTouche.length > 0 && (
        <div className="bg-bg-card border border-border rounded-lg p-4 theme-card">
          <h2 className="text-sm font-semibold text-fg-primary mb-2">Ce que je ne touche pas</h2>
          <ul className="space-y-2">
            {plan.nonTouche.map((n) => (
              <li key={n.nom} className="text-xs">
                <span className="text-fg-primary">{n.nom}</span>
                <span className="text-fg-dim"> : {n.raison}</span>
              </li>
            ))}
          </ul>
        </div>
      )}
    </aside>
  );
}
