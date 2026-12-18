import type { AppearanceView } from "../../shared/bindings/AppearanceView";

const SNIPPETS_ELEMENT = "jade-css-snippets";
const ACCENT_VARIABLES = ["--accent", "--accent-text", "--hover", "--selected"];
const FONT_VARIABLES: [keyof AppearanceView, string, string][] = [
  ["interfaceFont", "--font-interface", "system-ui, sans-serif"],
  ["textFont", "--font-text", "var(--font-interface)"],
  ["monospaceFont", "--font-monospace", "ui-monospace, monospace"],
];

/** Applies a vault's appearance to the page; the returned function undoes it. */
export function applyAppearance(
  appearance: AppearanceView,
  snippetCss: string,
): () => void {
  const style = document.documentElement.style;
  style.setProperty("--font-text-size", `${appearance.fontSize}px`);
  for (const [key, variable, fallback] of FONT_VARIABLES) {
    const font = (appearance[key] as string).trim();
    if (font !== "") {
      style.setProperty(variable, `${font}, ${fallback}`);
    }
  }
  if (appearance.accentColor !== "") {
    style.setProperty("--accent", appearance.accentColor);
    style.setProperty("--accent-text", appearance.accentColor);
    style.setProperty("--hover", tint(appearance.accentColor, 8));
    style.setProperty("--selected", tint(appearance.accentColor, 16));
  }
  const snippets = document.createElement("style");
  snippets.id = SNIPPETS_ELEMENT;
  snippets.textContent = snippetCss;
  document.head.append(snippets);
  return () => {
    style.removeProperty("--font-text-size");
    for (const [, variable] of FONT_VARIABLES) {
      style.removeProperty(variable);
    }
    for (const variable of ACCENT_VARIABLES) {
      style.removeProperty(variable);
    }
    snippets.remove();
  };
}

function tint(color: string, percent: number): string {
  return `color-mix(in srgb, ${color} ${percent}%, transparent)`;
}
