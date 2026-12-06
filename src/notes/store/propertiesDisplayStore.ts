import { create } from "zustand";
import { notesGateway } from "../gateway/notesGateway";

export type PropertiesDisplay = "visible" | "hidden" | "source";

type PropertiesDisplayState = {
  display: PropertiesDisplay;
  load: () => Promise<void>;
  change: (display: PropertiesDisplay) => Promise<void>;
};

export const usePropertiesDisplay = create<PropertiesDisplayState>((set) => ({
  display: "visible",
  load: async () =>
    set({
      display: (await notesGateway.getPropertiesDisplay()) as PropertiesDisplay,
    }),
  change: async (display) => {
    await notesGateway.setPropertiesDisplay(display);
    set({ display });
  },
}));
