import "katex/dist/katex.min.css";
import MarkdownIt from "markdown-it";
import footnotes from "markdown-it-footnote";
import {
  imageSize,
  isExternal,
  isImage,
  mediaKind,
  safeDecode,
} from "../images/imageFiles";
import { isBase } from "../bases/isBase";
import { installMath } from "./mathRules";
import { installRules } from "./markdownRules";

const markdown = new MarkdownIt({ html: false, linkify: true });
installRules(markdown);
installMath(markdown);
markdown.use(footnotes);

markdown.inline.ruler.before("link", "wikilink", (state, silent) => {
  const embed = state.src.startsWith("![[", state.pos);
  const start = embed ? state.pos + 1 : state.pos;
  if (state.src.slice(start, start + 2) !== "[[") {
    return false;
  }
  const end = state.src.indexOf("]]", start + 2);
  if (end === -1) {
    return false;
  }
  const link = parseWikilink(state.src.slice(start + 2, end));
  if (link === null) {
    return false;
  }
  if (!silent && embed && isBase(link.target)) {
    const token = state.push("base_embed", "", 0);
    token.meta = link;
  } else if (!silent && embed && mediaKind(link.target) !== null) {
    const token = state.push("media_embed", "", 0);
    token.meta = link;
  } else if (!silent && embed && isImage(link.target)) {
    const [, alias] = state.src.slice(start + 2, end).split("|");
    const token = state.push("image_embed", "img", 0);
    token.meta = { target: link.target, ...imageSize(alias) };
  } else if (!silent) {
    const token = state.push("wikilink", "", 0);
    token.meta = { ...link, embed };
  }
  state.pos = end + 2;
  return true;
});

const renderLinkOpen =
  markdown.renderer.rules.link_open ??
  ((tokens, index, options, _env, self) =>
    self.renderToken(tokens, index, options));

markdown.renderer.rules.link_open = (tokens, index, options, env, self) => {
  const token = tokens[index];
  const href = String(token?.attrGet("href") ?? "");
  if (token && href !== "" && !href.startsWith("#") && !hasScheme(href)) {
    const [path = "", ...subpath] = href.split("#");
    token.attrSet("class", "wikilink");
    token.attrSet("data-target", safeDecode(path));
    if (subpath.length > 0) {
      token.attrSet("data-subpath", safeDecode(subpath.join("#")));
    }
  }
  return renderLinkOpen(tokens, index, options, env, self);
};

function hasScheme(href: string): boolean {
  return /^[a-z][a-z0-9+.-]*:/i.test(href);
}

markdown.renderer.rules.wikilink = (tokens, index) => {
  const { target, label, heading, embed } = tokens[index]?.meta as Wikilink & {
    embed: boolean;
  };
  const escape = markdown.utils.escapeHtml;
  const kind = embed ? "wikilink embed" : "wikilink";
  const linked = heading ? ` data-subpath="${escape(heading)}"` : "";
  const card = `<a class="${kind}" href="#" data-target="${escape(target)}"${linked}>${escape(label)}</a>`;
  if (!embed || !isNote(target)) {
    return card;
  }
  const subpath = heading ? ` data-embed-subpath="${escape(heading)}"` : "";
  return `<span class="embedded-note" data-embed-target="${escape(target)}"${subpath}>${card}</span>`;
};

function isNote(target: string): boolean {
  return !/\.canvas$/i.test(target);
}

markdown.renderer.rules.base_embed = (tokens, index) => {
  const { target, heading } = tokens[index]?.meta as Wikilink;
  const escape = markdown.utils.escapeHtml;
  const view = heading ? ` data-base-view="${escape(heading)}"` : "";
  return `<span class="embedded-base" data-base-file="${escape(target)}"${view}></span>`;
};

type Wikilink = { target: string; label: string; heading?: string };
type Images = Record<string, string | null>;
type ImageEnv = { images?: Images };

markdown.renderer.rules.image_embed = (tokens, index, _options, env) => {
  const { target, width, height } = tokens[index]?.meta as {
    target: string;
    width?: number;
    height?: number;
  };
  return imageTag(
    target,
    (env as ImageEnv | undefined)?.images,
    "",
    width,
    height,
  );
};

markdown.renderer.rules.media_embed = (tokens, index, _options, env) => {
  const { target, heading } = tokens[index]?.meta as Wikilink;
  const escape = markdown.utils.escapeHtml;
  const url = (env as ImageEnv | undefined)?.images?.[target];
  if (!url) {
    return `<span class="embed-image missing" data-media="${escape(target)}">${escape(target)}</span>`;
  }
  const source = escape(url);
  switch (mediaKind(target)) {
    case "audio":
      return `<audio class="embed-audio" controls src="${source}" data-media="${escape(target)}"></audio>`;
    case "video":
      return `<video class="embed-video" controls src="${source}" data-media="${escape(target)}"></video>`;
    default: {
      const page = heading?.startsWith("page=") ? `#${escape(heading)}` : "";
      return `<iframe class="embed-pdf" src="${source}${page}" title="${escape(target)}" data-media="${escape(target)}"></iframe>`;
    }
  }
};

markdown.renderer.rules.image = (tokens, index, _options, env) => {
  const token = tokens[index];
  const source = String(token?.attrGet("src") ?? "");
  const alt = token?.children?.map((child) => child.content).join("") ?? "";
  const target = isExternal(source) ? source : safeDecode(source);
  return imageTag(target, (env as ImageEnv | undefined)?.images, alt);
};

function imageTag(
  target: string,
  images: Images | undefined,
  alt: string,
  width?: number,
  height?: number,
): string {
  const escape = markdown.utils.escapeHtml;
  const url = isExternal(target) ? target : images?.[target];
  if (!url) {
    return `<span class="embed-image missing" data-image="${escape(target)}">${escape(target)}</span>`;
  }
  const size = `${width ? ` width="${width}"` : ""}${height ? ` height="${height}"` : ""}`;
  return `<img class="embed-image" src="${escape(url)}" alt="${escape(alt)}" data-image="${escape(target)}"${size} loading="lazy">`;
}

function parseWikilink(inner: string): Wikilink | null {
  const [reference = "", alias] = inner.split("|");
  const [target = "", heading] = reference.split("#");
  const cleanTarget = target.trim();
  if (cleanTarget === "") {
    return null;
  }
  const fallback = heading ? `${cleanTarget} › ${heading.trim()}` : cleanTarget;
  return {
    target: cleanTarget,
    label: alias?.trim() || fallback,
    heading: heading?.trim(),
  };
}

export function renderMarkdown(source: string, images?: Images): string {
  return markdown.render(source, { images });
}
