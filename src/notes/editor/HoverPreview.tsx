import { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { useEditor } from "../store/editorStore";
import { notesGateway } from "../gateway/notesGateway";
import {
  useHoverPreview,
  type HoverPreviewRequest,
} from "../store/hoverPreviewStore";
import { followLink } from "../ui/followLink";
import styles from "./NoteView.module.css";
import { bodyOf } from "./outline";
import { Preview } from "./Preview";

type Shown = { request: HoverPreviewRequest; path: string; content: string };

export function HoverPreview() {
  const request = useHoverPreview((state) => state.request);
  const [shown, setShown] = useState<Shown | null>(null);

  useEffect(() => {
    if (request === null) {
      return;
    }
    let current = true;
    void reportingErrors(async () => {
      const [resolved] = await notesGateway.resolveLinks(
        [request.target],
        useEditor.getState().path,
      );
      if (!resolved?.path) {
        return;
      }
      const content = await notesGateway.readNote(resolved.path);
      if (current) {
        setShown({ request, path: resolved.path, content });
      }
    });
    return () => {
      current = false;
    };
  }, [request]);

  useEffect(() => {
    const close = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        useHoverPreview.getState().hide();
      }
    };
    window.addEventListener("keydown", close);
    return () => window.removeEventListener("keydown", close);
  }, []);

  if (request === null || shown?.request !== request) {
    return null;
  }
  return createPortal(
    <div
      role="dialog"
      aria-label={shown.path}
      className={styles.hoverPreview}
      style={{
        left: Math.min(request.x + 8, window.innerWidth - 420),
        top: Math.min(request.y + 16, window.innerHeight - 320),
      }}
      onMouseEnter={() => useHoverPreview.getState().keep()}
      onMouseLeave={() => useHoverPreview.getState().leave()}
    >
      <Preview
        path={shown.path}
        source={bodyOf(shown.content)}
        onFollow={(target) => {
          useHoverPreview.getState().hide();
          followLink(target);
        }}
      />
    </div>,
    document.body,
  );
}
