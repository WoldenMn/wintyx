import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useInvoke, invalidateCache } from "../../hooks/use-invoke";
import { useToast } from "../../components/ui/Toast";
import { useConfirm } from "../../components/ui/ConfirmDialog";
import { ActionButton } from "../../components/ui/ActionButton";
import { Badge } from "../../components/ui/Badge";
import { describeError } from "../../lib/helpers";
import type { GardeView, Laisse, RemiseGarde, SuiviElement, SuiviGarde } from "../../lib/types";

const GARDE_LIBELLE: Record<string, string> = {
  Ready: "active",
  Running: "en cours",
  Disabled: "coupée",
  absente: "jamais activée",
};

const GESTE_VALEUR_REMISE = "valeur remise";

const GARDE_NOTICE =
  "Un réglage à toi ? Éteins « Suivi par la garde » sur sa carte : elle le laisse. Tout vit dans %APPDATA%\\Wintyx\\reglages.json.";

interface GuardSwitchProps {
  titre: string;
  suivi: SuiviElement;
  busy: boolean;
  onToggle: (suivre: boolean) => void;
}

export function GuardSwitch({ titre, suivi, busy, onToggle }: GuardSwitchProps) {
  const aucune = suivi.laissees === 0;
  const toutes = suivi.total > 0 && suivi.laissees === suivi.total;
  const partiel = !aucune && !toutes;
  const libelle = partiel ? `${suivi.laissees} sur ${suivi.total} laissé${suivi.laissees > 1 ? "s" : ""}` : "Suivi par la garde";
  const piste = aucune ? "bg-accent border-accent" : partiel ? "bg-warning border-warning" : "bg-bg-elevated border-fg-muted";
  const bouton = aucune ? "translate-x-3 bg-on-accent" : partiel ? "translate-x-1.5 bg-on-semantic" : "translate-x-0 bg-fg-muted";
  return (
    <button
      type="button"
      role="switch"
      aria-checked={partiel ? "mixed" : aucune}
      aria-label={`Suivi par la garde : ${titre}${partiel ? ` (${libelle})` : ""}`}
      title={partiel ? "Un clic : tout est de nouveau suivi" : aucune ? "La garde remet ce réglage s'il est défait" : "La garde laisse ce réglage comme tu l'as mis"}
      disabled={busy || suivi.total === 0}
      onClick={() => onToggle(!aucune)}
      className="inline-flex items-center gap-2 text-xs text-fg-muted hover:text-fg-primary disabled:opacity-50 disabled:cursor-not-allowed"
    >
      <span aria-hidden="true" className={`relative inline-block w-7 h-4 rounded-full border transition-colors ${piste}`}>
        <span className={`absolute top-0.5 left-0.5 w-2.5 h-2.5 rounded-full transition-transform ${bouton}`} />
      </span>
      {libelle}
    </button>
  );
}

function RemiseLine({
  r,
  laisse,
  busy,
  onLeave,
  onRestore,
}: {
  r: RemiseGarde;
  laisse: Laisse | undefined;
  busy: string | null;
  onLeave: (r: RemiseGarde) => void;
  onRestore: (r: RemiseGarde) => void;
}) {
  return (
    <li className="text-xs border-t border-border pt-2">
      <p className="text-fg-primary break-all">{r.quoi}</p>
      <p className="text-fg-dim">
        trouvé : {r.trouve || "?"} · remis : {r.remis || "?"}
      </p>
      {laisse ? (
        <p className="mt-1">
          <Badge variant={laisse.geste === GESTE_VALEUR_REMISE ? "success" : "neutral"}>
            {laisse.geste === GESTE_VALEUR_REMISE ? "ta valeur est remise, la garde la laisse" : "laissé comme ça"}
          </Badge>
        </p>
      ) : (
        <div className="mt-1 flex flex-wrap gap-2">
          <ActionButton loading={busy === `laisser:${r.identite}`} disabled={busy !== null} onClick={() => onLeave(r)}>
            Laisser comme ça
          </ActionButton>
          <ActionButton requiresAdmin loading={busy === `remettre:${r.identite}`} disabled={busy !== null} onClick={() => onRestore(r)}>
            Remettre ma valeur
          </ActionButton>
        </div>
      )}
    </li>
  );
}

export function GuardCard({ suivi, onTrackingChanged, onSystemChanged }: { suivi: SuiviGarde | null; onTrackingChanged: () => void; onSystemChanged: () => void }) {
  const { data, error, refresh } = useInvoke<GardeView>("get_plan_guard");
  const [busy, setBusy] = useState<string | null>(null);
  const toast = useToast();
  const confirm = useConfirm();
  const active = data?.etat === "Ready" || data?.etat === "Running";
  const laisses = suivi?.laisses ?? [];
  const remises = data?.bilan?.remises ?? [];

  const toggle = async () => {
    setBusy("garde");
    try {
      const etat = await invoke<string>("set_plan_guard", { active: !active });
      toast.success(`Garde : ${GARDE_LIBELLE[etat] ?? etat}`);
    } catch (e) {
      toast.error(`Erreur : ${describeError(e)}`);
    } finally {
      setBusy(null);
      invalidateCache("get_plan_guard");
      refresh();
    }
  };

  const leave = async (r: RemiseGarde) => {
    setBusy(`laisser:${r.identite}`);
    try {
      const note = await invoke<string | null>("leave_guard_operation", { identite: r.identite });
      if (note) toast.warning(note);
      else toast.success("La garde laisse ce réglage comme ça.");
    } catch (e) {
      toast.error(`Erreur : ${describeError(e)}`);
    } finally {
      setBusy(null);
      onTrackingChanged();
    }
  };

  const restore = async (r: RemiseGarde) => {
    const ok = await confirm({
      title: "Remettre ma valeur",
      message: `${r.quoi} : remettre « ${r.trouve} », la valeur trouvée par la garde. Elle laissera ensuite ce réglage comme tu l'as mis.`,
      confirmLabel: "Remettre ma valeur",
      variant: "warning",
    });
    if (!ok) return;
    setBusy(`remettre:${r.identite}`);
    try {
      toast.success(await invoke<string>("restore_guard_operation", { identite: r.identite }));
    } catch (e) {
      toast.error(`Erreur : ${describeError(e)}`);
    } finally {
      setBusy(null);
      onSystemChanged();
    }
  };

  return (
    <div className="bg-bg-card border border-border rounded-lg p-4 theme-card">
      <div className="flex items-center justify-between gap-2 mb-1">
        <h2 className="text-sm font-semibold text-fg-primary">Garde du lundi</h2>
        {data && <Badge variant={active ? "success" : "neutral"}>{GARDE_LIBELLE[data.etat] ?? data.etat}</Badge>}
      </div>
      <p className="text-xs text-fg-muted mb-2">{GARDE_NOTICE}</p>
      <p className="text-xs text-fg-dim mb-3">
        Chaque lundi à 12:00, elle remet ce qui a été validé si une mise à jour l'a défait, et te dit quoi. Une appli revenue est signalée, jamais retirée seule.
      </p>
      {error && <p className="text-xs text-danger mb-2">{error}</p>}
      {suivi?.note && <p className="text-xs text-warning mb-2">{suivi.note}</p>}
      {data?.bilan && (
        <p className="text-xs text-fg-muted mb-2">
          Dernier passage {data.bilan.date.replace("T", " ")} : {data.bilan.verifies} vérifiés, {data.bilan.remis} remis, {data.bilan.laisses ?? 0} laissé(s),{" "}
          {data.bilan.erreurs} erreur(s)
          {data.bilan.applisRevenues.length > 0 && `, revenues : ${data.bilan.applisRevenues.join(", ")}`}
        </p>
      )}
      {remises.length > 0 && (
        <ul aria-label="Remis au dernier passage" className="space-y-2 mb-3 max-h-80 overflow-y-auto pr-1">
          {remises.map((r) => (
            <RemiseLine
              key={r.identite}
              r={r}
              laisse={laisses.find((l) => l.identite === r.identite)}
              busy={busy}
              onLeave={(x) => void leave(x)}
              onRestore={(x) => void restore(x)}
            />
          ))}
        </ul>
      )}
      <ActionButton variant={active ? "warning" : "success"} requiresAdmin loading={busy === "garde"} disabled={busy !== null && busy !== "garde"} onClick={() => void toggle()}>
        {active ? "Couper la garde" : "Activer la garde"}
      </ActionButton>
    </div>
  );
}
