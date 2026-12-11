import { openUrl } from "@tauri-apps/plugin-opener";
import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type MouseEvent,
} from "react";
import { createPortal } from "react-dom";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { EmbeddedBase } from "../bases/EmbeddedBase";
import { EmbeddedNote } from "./EmbeddedNote";
import { imageEmbedsIn, mediaEmbedsIn } from "../images/imageFiles";
import { ImageLightbox } from "../images/ImageLightbox";
import { useHoverPreview } from "../store/hoverPreviewStore";
import { useImages } from "../store/imageStore";
import { useReveal } from "../store/revealStore";
import styles from "./NoteView.module.css";
import { drawDiagrams } from "./mermaidDiagrams";
import { renderMarkdown } from "./renderMarkdown";

const HEADINGS =
  ":scope > h1, :scope > h2, :scope > h3, :scope > h4, :scope > h5, :scope > h6";

const EMBEDDED_BASES = "[data-base-file], [data-base-code]";
const EMBEDDED_NOTES = "[data-embed-target]";
const DIAGRAMS = "[data-mermaid]";
const MAX_EMBED_DEPTH = 3;

type PreviewProps = {
  path: string;
  source: string;
  onFollow: (target: string, newTab: boolean) => void;
  onToggleTask?: (line: number) => void;
  onTag?: (tag: string) => void;
  depth?: number;
};

const MIDDLE_BUTTON = 1;

function showLinkPreview(event: MouseEvent<HTMLElement>) {
  const target = (event.target as HTMLElement).closest<HTMLElement>(
    "a[data-target]",
  )?.dataset.target;
  if (target && (event.metaKey || event.ctrlKey)) {
    useHoverPreview.getState().show(target, event.clientX, event.clientY);
  }
}

export function Preview({
  path,
  source,
  onFollow,
  onToggleTask,
  onTag,
  depth = 0,
}: PreviewProps) {
  const urls = useImages((state) => state.urls);
  const [enlarged, setEnlarged] = useState<{ src: string; alt: string } | null>(
    null,
  );
  const html = useMemo(() => renderMarkdown(source, urls), [source, urls]);
  const article = useRef<HTMLElement>(null);
  const reveal = useReveal((state) => state.request);
  const [bases, setBases] = useState<HTMLElement[]>([]);
  const [notes, setNotes] = useState<HTMLElement[]>([]);

  useLayoutEffect(() => {
    setBases(
      Array.from(
        article.current?.querySelectorAll<HTMLElement>(EMBEDDED_BASES) ?? [],
      ),
    );
    const embedded =
      depth < MAX_EMBED_DEPTH
        ? Array.from(
            article.current?.querySelectorAll<HTMLElement>(EMBEDDED_NOTES) ??
              [],
          ).filter((element) => !element.parentElement?.closest(EMBEDDED_NOTES))
        : [];
    embedded.forEach((element) => element.replaceChildren());
    setNotes(embedded);
  }, [html, depth]);

  useEffect(() => {
    const diagrams = Array.from(
      article.current?.querySelectorAll<HTMLElement>(DIAGRAMS) ?? [],
    );
    void reportingErrors(() => drawDiagrams(diagrams));
  }, [html]);

  useEffect(() => {
    if (reveal === null || !article.current) {
      return;
    }
    const headings = article.current.querySelectorAll(HEADINGS);
    headings[reveal.heading]?.scrollIntoView({ block: "start" });
  }, [reveal]);

  useEffect(() => {
    const lines = source.split("\n");
    const targets = [
      ...lines.flatMap(imageEmbedsIn).map((embed) => embed.target),
      ...lines.flatMap(mediaEmbedsIn),
    ];
    if (targets.length > 0) {
      void reportingErrors(() => useImages.getState().resolve(targets));
    }
  }, [source]);

  const handleClick = (event: MouseEvent<HTMLElement>) => {
    const element = event.target as HTMLElement;
    if (element instanceof HTMLImageElement) {
      setEnlarged({ src: element.src, alt: element.alt });
      return;
    }
    if (element instanceof HTMLInputElement && element.dataset.line) {
      event.preventDefault();
      onToggleTask?.(Number(element.dataset.line));
      return;
    }
    const tag = element.closest<HTMLElement>("[data-tag]")?.dataset.tag;
    if (tag) {
      onTag?.(tag);
      return;
    }
    const anchor = element.closest("a");
    if (!anchor) {
      return;
    }
    event.preventDefault();
    const { target, subpath } = anchor.dataset;
    const fragment = anchor.getAttribute("href") ?? "";
    if (fragment.startsWith("#") && fragment.length > 1) {
      revealFootnote(fragment.slice(1));
    } else if (target) {
      onFollow(
        subpath ? `${target}#${subpath}` : target,
        event.metaKey || event.ctrlKey || event.button === MIDDLE_BUTTON,
      );
    } else if (/^https?:\/\//.test(anchor.href)) {
      void openUrl(anchor.href);
    }
  };
  const revealFootnote = (id: string) =>
    Array.from(article.current?.querySelectorAll("[id]") ?? [])
      .find((element) => element.id === id)
      ?.scrollIntoView({ block: "center" });

  return (
    <>
      <article
        ref={article}
        className={styles.preview}
        onClick={handleClick}
        onAuxClick={(event) => {
          if (
            event.button === MIDDLE_BUTTON &&
            (event.target as HTMLElement).closest("a[data-target]")
          ) {
            handleClick(event);
          }
        }}
        onMouseOver={showLinkPreview}
        onMouseOut={(event) => {
          if ((event.target as HTMLElement).closest("a[data-target]")) {
            useHoverPreview.getState().leave();
          }
        }}
        dangerouslySetInnerHTML={{ __html: html }}
      />
      {bases.map((element, index) =>
        createPortal(
          <EmbeddedBase
            note={path}
            file={element.dataset.baseFile}
            code={element.dataset.baseCode}
            view={element.dataset.baseView}
          />,
          element,
          index,
        ),
      )}
      {notes.map((element, index) =>
        createPortal(
          <EmbeddedNote
            target={element.dataset.embedTarget ?? ""}
            subpath={element.dataset.embedSubpath}
            depth={depth}
            onFollow={onFollow}
          />,
          element,
          `note-${index}`,
        ),
      )}
      {enlarged && (
        <ImageLightbox
          src={enlarged.src}
          alt={enlarged.alt}
          onClose={() => setEnlarged(null)}
        />
      )}
    </>
  );
}
