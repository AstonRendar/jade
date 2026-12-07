const FENCE = /^\s*(```|~~~)/;
const SEPARATOR = /^---\s*$/;

export function slidesOf(body: string): string[] {
  const slides: string[][] = [[]];
  let inFence = false;
  for (const line of body.split("\n")) {
    if (FENCE.test(line)) {
      inFence = !inFence;
    }
    if (!inFence && SEPARATOR.test(line)) {
      slides.push([]);
    } else {
      slides[slides.length - 1]?.push(line);
    }
  }
  return slides
    .map((lines) => lines.join("\n").trim())
    .filter((slide) => slide !== "");
}
