import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useEditor } from "../store/editorStore";
import { useReveal } from "../store/revealStore";
import { useVault } from "../store/vaultStore";

/** Where a followed link opens: the current tab, a new tab or a new pane. */
export type LinkTarget = "here" | "tab" | "split";

const MIDDLE_BUTTON = 1;

/** Obsidian's clicks: `Mod`+`Alt` opens a new pane, `Mod` or the middle button a new tab. */
export function linkTargetOf(event: {
  metaKey: boolean;
  ctrlKey: boolean;
  altKey: boolean;
  button: number;
}): LinkTarget {
  const mod = event.metaKey || event.ctrlKey;
  if (mod && event.altKey) {
    return "split";
  }
  return mod || event.button === MIDDLE_BUTTON ? "tab" : "here";
}

export function followLink(reference: string, where: LinkTarget = "here") {
  const [target = "", ...rest] = reference.split("#");
  const subpath = rest.join("#").trim();
  void reportingErrors(async () => {
    await useEditor.getState().flush();
    const current = useEditor.getState().path;
    let path = current;
    if (target.trim() !== "" || current === null) {
      const followed = await notesGateway.followLink(target, current);
      if (followed.created) {
        await useVault.getState().refresh();
      }
      path = followed.path;
    }
    if (path === null) {
      return;
    }
    if (subpath !== "") {
      useReveal.getState().revealIn(path, subpath);
    }
    if (where === "split") {
      useVault.getState().split("row", path);
    } else if (where === "tab") {
      useVault.getState().openInNewTab(path);
    } else {
      useVault.getState().select(path);
    }
  });
}
