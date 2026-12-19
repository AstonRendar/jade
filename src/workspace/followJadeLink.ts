import { notesGateway } from "../notes/gateway/notesGateway";
import { flushEditors } from "../notes/store/editorStore";
import { useSearch } from "../notes/store/searchStore";
import { useVault } from "../notes/store/vaultStore";
import { usePreferences } from "../preferences/store/preferencesStore";
import type { ErrorView } from "../shared/bindings/ErrorView";
import { findVault, parseJadeLink } from "./jadeLinks";

/** Opens the vault, note or search a `jade://` link names; unknown links are ignored. */
export async function followJadeLink(url: string): Promise<void> {
  const link = parseJadeLink(url);
  if (link === null) {
    return;
  }
  const preferences = usePreferences.getState();
  if (preferences.preferences === null) {
    await preferences.load();
  }
  const open = useVault.getState().vault?.path ?? null;
  const path = findVault(
    link.vault,
    open,
    usePreferences.getState().preferences?.recentVaults ?? [],
  );
  if (path === null) {
    throw failure("vault_not_found");
  }
  if (path !== open) {
    await flushEditors();
    await useVault.getState().open(path);
  }
  if (link.action === "search") {
    useSearch.getState().show(link.query);
  } else if (link.file !== null && link.file !== "") {
    const [resolved] = await notesGateway.resolveFiles([link.file]);
    if (!resolved?.path) {
      throw failure("not_found", link.file);
    }
    useVault.getState().select(resolved.path);
  }
}

function failure(code: ErrorView["code"], path?: string): ErrorView {
  return { code, params: path === undefined ? {} : { path } };
}
