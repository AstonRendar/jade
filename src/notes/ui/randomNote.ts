import { useVault } from "../store/vaultStore";

export function openRandomNote(random: () => number = Math.random) {
  const { entries, selected, select } = useVault.getState();
  const notes = entries.filter(
    (entry) => entry.kind === "note" && entry.path !== selected,
  );
  const note = notes[Math.floor(random() * notes.length)];
  if (note !== undefined) {
    select(note.path);
  }
}
