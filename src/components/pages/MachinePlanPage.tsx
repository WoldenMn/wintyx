import { useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ChevronDown, ChevronRight } from "lucide-react";
import { useInvoke, invalidateCache } from "../../hooks/use-invoke";
import { useToast } from "../../components/ui/Toast";
import { useConfirm } from "../../components/ui/ConfirmDialog";
import { PageHeader } from "../../components/ui/PageHeader";
import { PageLoader } from "../../components/ui/PageLoader";
import { ErrorState } from "../../components/ui/ErrorState";
import { EmptyState } from "../../components/ui/EmptyState";
import { ActionButton } from "../../components/ui/ActionButton";
import { Badge, type BadgeVariant } from "../../components/ui/Badge";
import { GuardSwitch } from "./MachinePlanGuard";
import { MachinePlanSide } from "./MachinePlanSide";
import { describeError } from "../../lib/helpers";
import type { ApercuView, MachinePlanView, ResultatView, SuiviElement, SuiviGarde } from "../../lib/types";

function resumeVariant(resume: string): BadgeVariant {
  if (resume.startsWith("illisible")) return "danger";
  if (resume.startsWith("à faire")) return "warning";
  if (resume === "déjà fait") return "success";
  return "neutral";
}

interface ElementRowProps {
  item: ApercuView;
  checked: boolean;
  onToggle: () => void;
  suivi: SuiviElement | undefined;
  suiviBusy: boolean;
  onSuivi: (suivre: boolean) => void;
}

function ElementRow({ item, checked, onToggle, suivi, suiviBusy, onSuivi }: ElementRowProps) {
  const [open, setOpen] = useState(false);
  const e = item.element;
  return (
    <div className="bg-bg-card border border-border rounded-lg p-4 theme-card">
      <div className="flex items-start gap-3">
        <input
          type="checkbox"
          checked={checked}
          onChange={onToggle}
          aria-label={`Inclure : ${e.titre}`}
          className="mt-1 h-4 w-4 accent-accent shrink-0"
        />
        <div className="flex-1 min-w-0">
          <div className="flex items-center gap-2 flex-wrap mb-1">
            <p className="text-sm font-medium text-fg-primary">{e.titre}</p>
            <Badge variant={resumeVariant(item.resume)}>{item.resume}</Badge>
            {e.gain && <Badge variant="info">{e.gain}</Badge>}
          </div>
          {e.pourquoi && <p className="text-xs text-fg-dim">{e.pourquoi}</p>}
          {e.origine && <p className="text-xs text-fg-muted mt-1">Source : {e.origine}</p>}
          <div className="mt-2 flex items-center justify-between gap-3 flex-wrap">
            <button
              type="button"
              onClick={() => setOpen((o) => !o)}
              aria-expanded={open}
              className="inline-flex items-center gap-1 text-xs text-fg-muted hover:text-fg-primary"
            >
              {open ? <ChevronDown size={14} aria-hidden="true" /> : <ChevronRight size={14} aria-hidden="true" />}
              {item.operations.length} opération{item.operations.length > 1 ? "s" : ""}
            </button>
            {suivi && <GuardSwitch titre={e.titre} suivi={suivi} busy={suiviBusy} onToggle={onSuivi} />}
          </div>
          {open && (
            <ul className="mt-2 space-y-1">
              {item.operations.map((o) => (
                <li key={o.quoi} className="text-xs flex justify-between gap-4 border-t border-border pt-1">
                  <span className="text-fg-dim break-all">{o.quoi}</span>
                  <span className={`shrink-0 ${o.erreur ? "text-danger" : o.conforme ? "text-success" : "text-warning"}`}>{o.libelle}</span>
                </li>
              ))}
            </ul>
          )}
        </div>
      </div>
    </div>
  );
}

function PlanView({ nom }: { nom: string }) {
  const { data: plan, isLoading, error, refresh } = useInvoke<MachinePlanView>("get_machine_plan", useMemo(() => ({ nom }), [nom]));
  const { data: suivi, error: suiviError, refresh: refreshSuivi } = useInvoke<SuiviGarde>("get_guard_tracking", useMemo(() => ({ nom }), [nom]));
  const [suiviBusy, setSuiviBusy] = useState(false);
  const defaults = useMemo(
    () => new Set((plan?.elements ?? []).filter((e) => e.element.defaut).map((e) => e.element.id)),
    [plan],
  );
  const [choix, setChoix] = useState<Set<string> | null>(null);
  const selection = choix ?? defaults;
  const [busy, setBusy] = useState(false);
  const [historyKey, setHistoryKey] = useState(0);
  const toast = useToast();
  const confirm = useConfirm();

  const groups = useMemo(() => {
    const map = new Map<string, ApercuView[]>();
    for (const item of plan?.elements ?? []) {
      const list = map.get(item.element.famille) ?? [];
      list.push(item);
      map.set(item.element.famille, list);
    }
    return Array.from(map.entries());
  }, [plan]);

  if (isLoading) return <PageLoader />;
  if (error || !plan) return <ErrorState message={error ?? "Plan introuvable"} onRetry={refresh} />;

  const toggle = (id: string) =>
    setChoix((s) => {
      const next = new Set(s ?? defaults);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });

  const reloadSuivi = () => {
    invalidateCache("get_guard_tracking");
    refreshSuivi();
  };

  const reload = () => {
    reloadSuivi();
    invalidateCache("get_machine_plan");
    refresh();
    setHistoryKey((k) => k + 1);
  };

  const setSuivi = async (element: string, suivre: boolean) => {
    setSuiviBusy(true);
    try {
      const r = await invoke<SuiviGarde>("set_guard_tracking", { nom, element, suivi: suivre });
      if (r.note) toast.warning(r.note);
      toast.success(suivre ? "La garde suit de nouveau ce réglage." : "La garde laisse ce réglage comme tu l'as mis.");
    } catch (e) {
      toast.error(`Erreur : ${describeError(e)}`);
    } finally {
      setSuiviBusy(false);
      reloadSuivi();
    }
  };

  const apply = async () => {
    const ids = Array.from(selection);
    const ok = await confirm({
      title: "Appliquer la sélection",
      message: `${ids.length} élément(s) du plan « ${nom} ». Un point de restauration et un instantané sont pris avant ; « Revenir à avant » remet tout.`,
      confirmLabel: "Appliquer",
      variant: "warning",
    });
    if (!ok) return;
    setBusy(true);
    try {
      const r = await invoke<ResultatView>("apply_machine_plan", { nom, ids });
      if (r.erreurs > 0) toast.warning(`Fini avec ${r.erreurs} erreur(s), détail dans le journal.`);
      else toast.success("Appliqué sans erreur. Redémarre quand tu veux pour tout prendre en compte.");
    } catch (e) {
      toast.error(`Erreur : ${describeError(e)}`);
    } finally {
      setBusy(false);
      reload();
    }
  };

  return (
    <div className="grid grid-cols-[minmax(0,1fr)_380px] gap-6 items-start">
      <div className="space-y-6 min-w-0">
        <div className="flex items-center justify-between gap-4 flex-wrap">
          <p className="text-sm text-fg-dim">
            {plan.machine ? `Machine : ${plan.machine} · ` : ""}
            {plan.elements.length} éléments, {selection.size} cochés
          </p>
          <div className="flex gap-2">
            <ActionButton onClick={reload} disabled={busy}>Relire l'état</ActionButton>
            <ActionButton variant="accent" requiresAdmin loading={busy} disabled={selection.size === 0} onClick={() => void apply()}>
              Appliquer la sélection
            </ActionButton>
          </div>
        </div>
        {suiviError && <p className="text-xs text-danger">Suivi par la garde illisible : {suiviError}</p>}
        {groups.map(([famille, items]) => (
          <section key={famille} aria-label={famille}>
            <h2 className="text-sm font-semibold text-fg-primary mb-3">{famille}</h2>
            <div className="grid grid-cols-2 gap-3">
              {items.map((item) => (
                <ElementRow
                  key={item.element.id}
                  item={item}
                  checked={selection.has(item.element.id)}
                  onToggle={() => toggle(item.element.id)}
                  suivi={suivi?.elements.find((s) => s.id === item.element.id)}
                  suiviBusy={suiviBusy}
                  onSuivi={(suivre) => void setSuivi(item.element.id, suivre)}
                />
              ))}
            </div>
          </section>
        ))}
      </div>
      <MachinePlanSide plan={plan} suivi={suivi} historyKey={historyKey} onChanged={reload} onTrackingChanged={reloadSuivi} />
    </div>
  );
}

export function MachinePlanPage() {
  const { data: noms, isLoading, error, refresh } = useInvoke<string[]>("list_machine_plans");
  const [choisi, setChoisi] = useState<string | null>(null);
  const nom = choisi ?? noms?.[0] ?? null;

  return (
    <div className="p-7">
      <PageHeader
        title="Plan de machine"
        subtitle="Les réglages propres à ce PC, avec aperçu, retour arrière et garde du lundi."
        actions={
          noms && noms.length > 1 ? (
            <select
              aria-label="Plan"
              value={nom ?? ""}
              onChange={(e) => setChoisi(e.target.value)}
              className="bg-bg-card border border-border rounded-lg px-3 py-2 text-sm text-fg-primary"
            >
              {noms.map((n) => (
                <option key={n} value={n}>{n}</option>
              ))}
            </select>
          ) : undefined
        }
      />
      {isLoading && <PageLoader />}
      {error && <ErrorState message={error} onRetry={refresh} />}
      {noms && noms.length === 0 && (
        <EmptyState
          title="Aucun plan de machine"
          hint="Un plan se pose une fois, en ligne de commande : wintyx-cli plan importer <plan.json> --nom <nom>. Il reste chez toi, dans %APPDATA%\Wintyx\plans."
        />
      )}
      {nom && <PlanView key={nom} nom={nom} />}
    </div>
  );
}

export default MachinePlanPage;
