import { create } from "zustand";
import type { FilesAndLinksView } from "../../shared/bindings/FilesAndLinksView";
import { notesGateway } from "../gateway/notesGateway";

type FilesAndLinksState = FilesAndLinksView & {
  load: () => Promise<void>;
  change: (settings: FilesAndLinksView) => Promise<void>;
};

export const useFilesAndLinks = create<FilesAndLinksState>((set) => ({
  newFileLocation: "root",
  newFileFolder: "",
  linkFormat: "shortest",
  markdownLinks: false,
  attachmentFolder: "/",
  excluded: [],
  trash: "system",
  load: async () => set(await notesGateway.getFilesAndLinks()),
  change: async (settings) => {
    await notesGateway.setFilesAndLinks(settings);
    set(settings);
  },
}));
