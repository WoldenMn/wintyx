import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, waitFor, fireEvent } from "@testing-library/react";
import { invoke } from "@tauri-apps/api/core";
import { ToastProvider } from "../../../components/ui/Toast";
import { ConfirmProvider } from "../../../components/ui/ConfirmDialog";
import { AdminProvider } from "../../../contexts/AdminContext";
import { MachinePlanPage } from "../MachinePlanPage";
import { invalidateCache } from "../../../hooks/use-invoke";
import type { MachinePlanView } from "../../../lib/types";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

const mockedInvoke = vi.mocked(invoke);

const PLAN: MachinePlanView = {
  nom: "essai",
  machine: null,
  date: "2026-01-01",
  elements: [
    {
      element: { id: "a", famille: "Télémétrie", defaut: true, titre: "Couper la télémétrie", pourquoi: "Pour essai", gain: "confidentialité", origine: "Essai" },
      resume: "à faire (1 sur 1)",
      aFaire: 1,
      operations: [{ quoi: "Registre Essai\\V = 0", libelle: "1", present: true, conforme: false, erreur: false }],
    },
    {
      element: { id: "b", famille: "À toi de choisir", defaut: false, titre: "Option facultative", pourquoi: "", gain: "", origine: "" },
      resume: "déjà fait",
      aFaire: 0,
      operations: [],
    },
  ],
  nonTouche: [{ nom: "Bureau à distance", raison: "doit marcher" }],
};

function mockBackend(plans: string[]) {
  mockedInvoke.mockImplementation((cmd: string) => {
    if (cmd === "list_machine_plans") return Promise.resolve(plans);
    if (cmd === "get_machine_plan") return Promise.resolve(PLAN);
    if (cmd === "get_plan_guard") return Promise.resolve({ etat: "absente", bilan: null });
    if (cmd === "list_plan_applications") return Promise.resolve([]);
    if (cmd === "get_state_publication") return Promise.resolve(true);
    if (cmd === "get_admin_status") return Promise.resolve({ isAdmin: true, canElevate: true });
    if (cmd === "apply_machine_plan") return Promise.resolve({ dossier: "x", erreurs: 0, lignes: [] });
    return Promise.resolve(null);
  });
}

function renderPage() {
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

beforeEach(() => {
  vi.clearAllMocks();
  invalidateCache();
});

describe("MachinePlanPage", () => {
  it("dit comment importer un plan quand il n'y en a aucun", async () => {
    mockBackend([]);
    renderPage();
    expect(await screen.findByText("Aucun plan de machine")).toBeInTheDocument();
  });

  it("coche par défaut les éléments recommandés et montre ce qui n'est pas touché", async () => {
    mockBackend(["essai"]);
    renderPage();
    const recommande = await screen.findByRole("checkbox", { name: /Couper la télémétrie/ });
    expect(recommande).toBeChecked();
    expect(screen.getByRole("checkbox", { name: /Option facultative/ })).not.toBeChecked();
    expect(screen.getByText("Bureau à distance")).toBeInTheDocument();
    expect(await screen.findByText("jamais activée")).toBeInTheDocument();
  });

  it("applique les seuls éléments cochés après confirmation", async () => {
    mockBackend(["essai"]);
    renderPage();
    const bouton = await screen.findByRole("button", { name: /appliquer la sélection/i });
    await waitFor(() => expect(bouton).toBeEnabled());
    fireEvent.click(bouton);
    fireEvent.click(await screen.findByRole("button", { name: /^Appliquer$/ }));
    await waitFor(() => expect(mockedInvoke).toHaveBeenCalledWith("apply_machine_plan", { nom: "essai", ids: ["a"] }));
  });
});
