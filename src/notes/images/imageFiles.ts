const IMAGE_EXTENSION = /\.(png|jpe?g|gif|bmp|svg|webp|avif)$/i;
const AUDIO_EXTENSION = /\.(mp3|wav|m4a|ogg|3gp|flac)$/i;
const VIDEO_EXTENSION = /\.(mp4|webm|ogv|mov|mkv)$/i;
const PDF_EXTENSION = /\.pdf$/i;

export type MediaKind = "audio" | "video" | "pdf";
const EMBED = /!\[\[([^\]|#]+)(?:\|([^\]]*))?\]\]/g;
const MARKDOWN_IMAGE = /!\[[^\]]*\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g;

export type ImageEmbed = { target: string; width?: number; height?: number };

export function isImage(path: string): boolean {
  return IMAGE_EXTENSION.test(path);
}

export function mediaKind(path: string): MediaKind | null {
  if (AUDIO_EXTENSION.test(path)) {
    return "audio";
  }
  if (VIDEO_EXTENSION.test(path)) {
    return "video";
  }
  return PDF_EXTENSION.test(path) ? "pdf" : null;
}

export function mediaEmbedsIn(line: string): string[] {
  return [...line.matchAll(EMBED)]
    .map((match) => match[1]?.trim() ?? "")
    .filter((target) => mediaKind(target) !== null);
}

export function isExternal(source: string): boolean {
  return /^(https?:|data:)/i.test(source);
}

export function imageSize(
  alias: string | undefined,
): Pick<ImageEmbed, "width" | "height"> {
  const match = /^\s*(\d+)(?:x(\d+))?\s*$/.exec(alias ?? "");
  if (!match) {
    return {};
  }
  return {
    width: Number(match[1]),
    height: match[2] === undefined ? undefined : Number(match[2]),
  };
}

export function imageEmbedsIn(line: string): ImageEmbed[] {
  const embeds: ImageEmbed[] = [];
  for (const match of line.matchAll(EMBED)) {
    const target = match[1]?.trim() ?? "";
    if (isImage(target)) {
      embeds.push({ target, ...imageSize(match[2]) });
    }
  }
  for (const match of line.matchAll(MARKDOWN_IMAGE)) {
    const source = match[1] ?? "";
    if (isExternal(source)) {
      embeds.push({ target: source });
    } else if (isImage(source)) {
      embeds.push({ target: safeDecode(source) });
    }
  }
  return embeds;
}

export function safeDecode(source: string): string {
  try {
    return decodeURI(source);
  } catch {
    return source;
  }
}

export function pastedImageName(type: string, now: Date): string {
  const extension = type.split("/")[1]?.replace("jpeg", "jpg") || "png";
  const pad = (value: number) => String(value).padStart(2, "0");
  const stamp = `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}`;
  return `Pasted image ${stamp}.${extension}`;
}

/** The line with the width of the `![[target]]` embed set, or `null` when it is not there. */
export function resizedEmbed(
  line: string,
  target: string,
  width: number,
): string | null {
  const embed = new RegExp(`!\\[\\[(${escaped(target)})(?:\\|[^\\]]*)?\\]\\]`);
  return embed.test(line)
    ? line.replace(
        embed,
        (_, name: string) => `![[${name}|${Math.max(1, Math.round(width))}]]`,
      )
    : null;
}

function escaped(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}
