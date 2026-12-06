import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useEditor } from "../store/editorStore";
import { useVault } from "../store/vaultStore";

export function localDate(now: Date) {
  const two = (value: number) => String(value).padStart(2, "0");
  return `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
}

export function openDailyNote(now: Date = new Date()): Promise<void> {
  const date = localDate(now);
  return reportingErrors(async () => {
    await useEditor.getState().flush();
    const daily = await notesGateway.openDailyNote(
      date,
      now.getHours(),
      now.getMinutes(),
    );
    if (daily.created) {
      await useVault.getState().refresh();
    }
    useVault.getState().select(daily.path);
  });
}
