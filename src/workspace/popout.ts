import { flushEditors } from "../notes/store/editorStore";
import { useVault } from "../notes/store/vaultStore";
import { windowGateway } from "../shared/gateway/windowGateway";

/** What a pop-out window shows: one file of the open vault. */
export type Popout = { vault: string; file: string };

export function popoutOf(search: string): Popout | null {
  const params = new URLSearchParams(search);
  const vault = params.get("vault");
  const file = params.get("file");
  return vault && file ? { vault, file } : null;
}

export function popoutUrl({ vault, file }: Popout): string {
  return `index.html?${new URLSearchParams({ vault, file }).toString()}`;
}

/** Opens a file of the open vault in a new desktop window. */
export async function openInNewWindow(file: string): Promise<void> {
  const vault = useVault.getState().vault;
  if (vault === null) {
    return;
  }
  await flushEditors();
  await windowGateway.open(
    `popout-${Date.now().toString(36)}`,
    popoutUrl({ vault: vault.path, file }),
    titleOf(file),
  );
}

/** Opens the tab in a new window and closes it here, like Obsidian's "Move to new window". */
export async function moveToNewWindow(file: string): Promise<void> {
  await openInNewWindow(file);
  useVault.getState().closeTab(file);
}

export function titleOf(file: string): string {
  return file.slice(file.lastIndexOf("/") + 1).replace(/\.md$/i, "");
}
