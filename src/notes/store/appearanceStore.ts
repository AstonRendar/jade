import { create } from "zustand";
import type { AppearanceView } from "../../shared/bindings/AppearanceView";
import { notesGateway } from "../gateway/notesGateway";

type AppearanceState = AppearanceView & {
  /** The CSS of the enabled snippets, in their order. */
  snippetCss: string;
  load: () => Promise<void>;
  change: (appearance: AppearanceView) => Promise<void>;
};

export const DEFAULT_APPEARANCE: AppearanceView = {
  fontSize: 16,
  accentColor: "",
  textFont: "",
  monospaceFont: "",
  interfaceFont: "",
  enabledSnippets: [],
  snippets: [],
};

export const useAppearance = create<AppearanceState>((set) => ({
  ...DEFAULT_APPEARANCE,
  snippetCss: "",
  load: async () => {
    const appearance = await notesGateway.getAppearance();
    set({ ...appearance, snippetCss: await snippetCssOf(appearance) });
  },
  change: async (appearance) => {
    await notesGateway.setAppearance(appearance);
    set({ ...appearance, snippetCss: await snippetCssOf(appearance) });
  },
}));

async function snippetCssOf(appearance: AppearanceView): Promise<string> {
  const enabled = appearance.enabledSnippets.filter((name) =>
    appearance.snippets.includes(name),
  );
  const css = await Promise.all(enabled.map(notesGateway.readSnippet));
  return css.join("\n");
}
