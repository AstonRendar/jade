import { create } from "zustand";

type AttachmentQueueState = {
  files: File[];
  add: (files: File[]) => void;
  take: () => File[];
};

export const useAttachmentQueue = create<AttachmentQueueState>((set, get) => ({
  files: [],
  add: (files) => set({ files: [...get().files, ...files] }),
  take: () => {
    const { files } = get();
    set({ files: [] });
    return files;
  },
}));
