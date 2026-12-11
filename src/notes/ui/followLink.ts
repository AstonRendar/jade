import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useEditor } from "../store/editorStore";
import { useReveal } from "../store/revealStore";
import { useVault } from "../store/vaultStore";

export function followLink(reference: string, newTab = false) {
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
    if (newTab) {
      useVault.getState().openInNewTab(path);
    } else {
      useVault.getState().select(path);
    }
  });
}
