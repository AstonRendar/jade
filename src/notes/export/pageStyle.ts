export const PAGE_SIZES = ["A3", "A4", "A5", "Letter", "Legal"] as const;
export const ORIENTATIONS = ["portrait", "landscape"] as const;
export const MARGINS = ["normal", "narrow", "none"] as const;

export type PageOptions = {
  size: (typeof PAGE_SIZES)[number];
  orientation: (typeof ORIENTATIONS)[number];
  margin: (typeof MARGINS)[number];
};

const MARGIN_SIZES: Record<PageOptions["margin"], string> = {
  normal: "20mm",
  narrow: "10mm",
  none: "0",
};

export function pageStyle({ size, orientation, margin }: PageOptions): string {
  const name = size.startsWith("A") ? size : size.toLowerCase();
  return `@page { size: ${name} ${orientation}; margin: ${MARGIN_SIZES[margin]}; }`;
}
