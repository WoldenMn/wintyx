import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, waitFor, fireEvent, within } from "@testing-library/react";
import { invoke } from "@tauri-apps/api/core";
import { ToastProvider } from "../../../components/ui/Toast";
import { ConfirmProvider } from "../../../components/ui/ConfirmDialog";
import { AdminProvider } from "../../../contexts/AdminContext";
import { MachinePlanPage } from "../MachinePlanPage";
import { invalidateCache } from "../../../hooks/use-invoke";
import type { ApercuView, GardeView, Laisse, MachinePlanView, RemiseGarde, SuiviGarde } from "../../../lib/types";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

const mockedInvoke = vi.mocked(invoke);

function element(id: string, titre: string): ApercuView {
  return {
    element: { id, famille: "Essai", defaut: true, titre, pourquoi: "", gain: "", origine: "" },
    resume: "déjà fait",
    aFaire: 0,
    operations: [],
  };
}

const PLAN: MachinePlanView = {
  nom: "essai",
  machine: null,
  date: "2026-01-01",
  elements: [element("a", "Réglage A"), element("b", "Réglage B"), element("c", "Réglage C")],
  nonTouche: [],
};

function remise(nom: string): RemiseGarde {
  return { quoi: `Tâche \\Editeur\\${nom} : désactivée`, element: "a", identite: `id-${nom}`, trouve: "Ready", remis: "Disabled" };
}

function laisse(nom: string, geste: string): Laisse {
  return { identite: `id-${nom}`, element: "a", quoi: nom, le: "2026-01-05T13:00:00", geste };
}

const GARDE: GardeView = {
  etat: "Ready",
  bilan: { date: "2026-01-05T12:00:00", verifies: 10, remis: 2, erreurs: 0, applisRevenues: [], laisses: 1, remises: [remise("Agent"), remise("Relais")] },
};

let suivi: SuiviGarde;
let isAdmin: boolean;

function renderPage() {
  mockedInvoke.mockImplementation((cmd: string, args?: unknown) => {
    const a = (args ?? {}) as Record<string, unknown>;
    if (cmd === "list_machine_plans") return Promise.resolve(["essai"]);
    if (cmd === "get_machine_plan") return Promise.resolve(PLAN);
    if (cmd === "get_plan_guard") return Promise.resolve(GARDE);
    if (cmd === "list_plan_applications") return Promise.resolve([]);
    if (cmd === "get_state_publication") return Promise.resolve(true);
    if (cmd === "get_admin_status") return Promise.resolve({ isAdmin, canElevate: true });
    if (cmd === "get_guard_tracking") return Promise.resolve(suivi);
    if (cmd === "set_guard_tracking") {
      suivi = {
        ...suivi,
        elements: suivi.elements.map((e) => (e.id === a.element ? { ...e, laissees: a.suivi ? 0 : e.total } : e)),
      };
      return Promise.resolve(suivi);
    }
    if (cmd === "leave_guard_operation" || cmd === "restore_guard_operation") {
      const nom = String(a.identite).replace("id-", "");
      suivi = { ...suivi, laisses: [laisse(nom, cmd === "leave_guard_operation" ? "laissé" : "valeur remise")] };
      return Promise.resolve(cmd === "leave_guard_operation" ? null : "Ready remis, la garde le laisse.");
    }
    return Promise.resolve(null);
  });
  return render(
    <AdminProvider>
      <ToastProvider>
        <ConfirmProvider>
          <MachinePlanPage />
        </ConfirmProvider>
      </ToastProvider>
    </AdminProvider>,
  );
}

async function ligne(nom: string) {
  const liste = await screen.findByRole("list", { name: "Remis au dernier passage" });
  return within(within(liste).getByText(new RegExp(nom)).closest("li") as HTMLElement);
}

beforeEach(() => {
  vi.clearAllMocks();
  invalidateCache();
  isAdmin = true;
  suivi = {
    elements: [
      { id: "a", laissees: 0, total: 2 },
      { id: "b", laissees: 3, total: 3 },
      { id: "c", laissees: 1, total: 4 },
    ],
    laisses: [],
    note: null,
  };
});

describe("Suivi par la garde", () => {
  it("montre allumé, éteint et partiel", async () => {
    renderPage();
    expect(await screen.findByRole("switch", { name: /Réglage A/ })).toHaveAttribute("aria-checked", "true");
    expect(screen.getByRole("switch", { name: /Réglage B/ })).toHaveAttribute("aria-checked", "false");
    const partiel = screen.getByRole("switch", { name: /Réglage C/ });
    expect(partiel).toHaveAttribute("aria-checked", "mixed");
    expect(partiel).toHaveTextContent("1 sur 4 laissé");
  });

  it("s'éteint et se rallume sans droits administrateur", async () => {
    isAdmin = false;
    renderPage();
    fireEvent.click(await screen.findByRole("switch", { name: /Réglage A/ }));
    await waitFor(() => expect(mockedInvoke).toHaveBeenCalledWith("set_guard_tracking", { nom: "essai", element: "a", suivi: false }));
    await waitFor(() => expect(screen.getByRole("switch", { name: /Réglage A/ })).toHaveAttribute("aria-checked", "false"));
    await waitFor(() => expect(screen.getByRole("switch", { name: /Réglage A/ })).toBeEnabled());
    fireEvent.click(screen.getByRole("switch", { name: /Réglage A/ }));
    await waitFor(() => expect(mockedInvoke).toHaveBeenCalledWith("set_guard_tracking", { nom: "essai", element: "a", suivi: true }));
  });

  it("partiel, un clic remet tout l'élément sous la garde", async () => {
    renderPage();
    fireEvent.click(await screen.findByRole("switch", { name: /Réglage C/ }));
    await waitFor(() => expect(mockedInvoke).toHaveBeenCalledWith("set_guard_tracking", { nom: "essai", element: "c", suivi: true }));
    await waitFor(() => expect(screen.getByRole("switch", { name: /Réglage C/ })).toHaveAttribute("aria-checked", "true"));
  });
});

describe("Carte « Garde du lundi »", () => {
  it("dit où garder un réglage à soi et ce qui a été remis", async () => {
    renderPage();
    expect(await screen.findByText(/Un réglage à toi \?.*reglages\.json/)).toBeInTheDocument();
    const agent = await ligne("Agent");
    expect(agent.getByText(/trouvé : Ready · remis : Disabled/)).toBeInTheDocument();
    expect((await ligne("Relais")).getByRole("button", { name: "Laisser comme ça" })).toBeEnabled();
  });

  it("« Laisser comme ça » marche sans droits, puis le dit à la place des boutons", async () => {
    isAdmin = false;
    renderPage();
    const agent = await ligne("Agent");
    await waitFor(() => expect(agent.getByRole("button", { name: /Remettre ma valeur/ })).toBeDisabled());
    fireEvent.click(agent.getByRole("button", { name: "Laisser comme ça" }));
    await waitFor(() => expect(mockedInvoke).toHaveBeenCalledWith("leave_guard_operation", { identite: "id-Agent" }));
    expect(await agent.findByText("laissé comme ça")).toBeInTheDocument();
    expect(agent.queryByRole("button")).toBeNull();
    expect((await ligne("Relais")).getAllByRole("button")).toHaveLength(2);
  });

  it("« Remettre ma valeur » demande confirmation, puis le dit à la place des boutons", async () => {
    renderPage();
    const relais = await ligne("Relais");
    await waitFor(() => expect(relais.getByRole("button", { name: "Remettre ma valeur" })).toBeEnabled());
    fireEvent.click(relais.getByRole("button", { name: "Remettre ma valeur" }));
    const dialogue = within(await screen.findByRole("dialog"));
    expect(mockedInvoke).not.toHaveBeenCalledWith("restore_guard_operation", expect.anything());
    fireEvent.click(dialogue.getByRole("button", { name: "Remettre ma valeur" }));
    await waitFor(() => expect(mockedInvoke).toHaveBeenCalledWith("restore_guard_operation", { identite: "id-Relais" }));
    expect(await relais.findByText(/ta valeur est remise/)).toBeInTheDocument();
    expect(relais.queryByRole("button")).toBeNull();
  });

  it("dit quand reglages.json est illisible", async () => {
    suivi = { ...suivi, note: "reglages.json illisible : rien n'est laissé, la garde suit tout" };
    renderPage();
    expect(await screen.findByText(/reglages\.json illisible/)).toBeInTheDocument();
  });
});
