import { useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { reportFrontendError } from "../lib/frontend-log";

/** Evenement emis par le backend quand Wintyx, deja ouvert, est relance avec `--page <id>`. */
export const OPEN_PAGE_EVENT = "ouvrir-page";

/**
 * Ouverture directe d'une page : `wintyx.exe --page <id>` au lancement, ou relance
 * d'une instance deja ouverte. Un id inconnu est ignore et journalise.
 */
export function useStartPage(isKnown: (id: string) => boolean, setPage: (id: string) => void) {
  useEffect(() => {
    let active = true;
    let unlisten: UnlistenFn | undefined;
    const open = (id: string | null | undefined) => {
      if (!id || !active) return;
      if (isKnown(id)) setPage(id);
      else reportFrontendError("start-page", `page inconnue : ${id}`, "warn");
    };
    invoke<string | null>("get_start_page")
      .then(open)
      .catch((e) => reportFrontendError("start-page", e));
    listen<string>(OPEN_PAGE_EVENT, (event) => open(event.payload))
      .then((fn) => {
        if (active) unlisten = fn;
        else fn();
      })
      .catch((e) => reportFrontendError("start-page", e));
    return () => {
      active = false;
      unlisten?.();
    };
  }, [isKnown, setPage]);
}
