import type { FollowedLinkView } from "../../shared/bindings/FollowedLinkView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useEditor } from "../store/editorStore";
import { useVault } from "../store/vaultStore";

export function localDate(now: Date) {
  const two = (value: number) => String(value).padStart(2, "0");
  return `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
}

export function openDailyNote(now: Date = new Date()): Promise<void> {
  return openDatedNote(notesGateway.openDailyNote, now);
}

export function createUniqueNote(now: Date = new Date()): Promise<void> {
  return openDatedNote(notesGateway.createUniqueNote, now);
}

function openDatedNote(
  open: (
    date: string,
    hour: number,
    minute: number,
  ) => Promise<FollowedLinkView>,
  now: Date,
): Promise<void> {
  return reportingErrors(async () => {
    await useEditor.getState().flush();
    const note = await open(localDate(now), now.getHours(), now.getMinutes());
    if (note.created) {
      await useVault.getState().refresh();
    }
    useVault.getState().select(note.path);
  });
}
