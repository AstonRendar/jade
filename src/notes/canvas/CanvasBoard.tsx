import { openUrl } from "@tauri-apps/plugin-opener";
import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type KeyboardEvent,
  type PointerEvent,
  type WheelEvent,
} from "react";
import { useTranslation } from "react-i18next";
import type { CanvasNodeView } from "../../shared/bindings/CanvasNodeView";
import type { CanvasView } from "../../shared/bindings/CanvasView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { EmbeddedNote } from "../editor/EmbeddedNote";
import { renderMarkdown } from "../editor/renderMarkdown";
import { notesGateway } from "../gateway/notesGateway";
import { isImage } from "../images/imageFiles";
import { useImages } from "../store/imageStore";
import { useVault } from "../store/vaultStore";
import { followLink, linkTargetOf } from "../ui/followLink";
import {
  addNode,
  anchorOf,
  connect,
  edgeCurve,
  facingSide,
  moveNodes,
  movingWith,
  nearestSide,
  removeItems,
  resizeNode,
  sideOf,
  updateEdge,
  updateNode,
  type NewNode,
  type Point,
  type Side,
} from "./canvasEdits";
import styles from "./CanvasBoard.module.css";

const SAVE_DELAY = 500;
const MIN_ZOOM = 0.1;
const MAX_ZOOM = 3;
const ZOOM_STEP = 1.2;
const SIDES: Side[] = ["top", "right", "bottom", "left"];
const COLORS = ["1", "2", "3", "4", "5", "6"];

type Viewport = { x: number; y: number; zoom: number };
type Gesture =
  | { kind: "pan"; start: Point; viewport: Viewport }
  | { kind: "move"; start: Point; ids: string[]; from: CanvasView }
  | { kind: "resize"; start: Point; node: CanvasNodeView }
  | { kind: "connect"; node: string; side: Side; at: Point };

export function CanvasBoard({ path }: { path: string }) {
  const { t } = useTranslation();
  const entries = useVault((state) => state.entries);
  const [canvas, setCanvas] = useState<CanvasView | null>(null);
  const [viewport, setViewport] = useState<Viewport>({ x: 0, y: 0, zoom: 1 });
  const [selected, setSelected] = useState<string[]>([]);
  const [editing, setEditing] = useState<string | null>(null);
  const [gesture, setGesture] = useState<Gesture | null>(null);
  const [adding, setAdding] = useState<"file" | "link" | null>(null);
  const board = useRef<HTMLDivElement>(null);
  const pending = useRef<CanvasView | null>(null);
  const timer = useRef<number | undefined>(undefined);

  const flush = useCallback(() => {
    window.clearTimeout(timer.current);
    const changed = pending.current;
    pending.current = null;
    if (changed !== null) {
      void reportingErrors(() => notesGateway.saveCanvas(path, changed));
    }
  }, [path]);

  useEffect(() => {
    let current = true;
    void reportingErrors(async () => {
      const read = await notesGateway.readCanvas(path);
      if (current) {
        setCanvas(read);
      }
    });
    return () => {
      current = false;
      flush();
    };
  }, [path, flush]);

  const change = (next: CanvasView) => {
    setCanvas(next);
    pending.current = next;
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(flush, SAVE_DELAY);
  };

  const files = useMemo(
    () => entries.filter((entry) => entry.kind !== "folder"),
    [entries],
  );

  if (canvas === null) {
    return <section className={styles.board} aria-busy="true" />;
  }

  const toBoard = (clientX: number, clientY: number): Point => {
    const rect = board.current?.getBoundingClientRect();
    return {
      x: (clientX - (rect?.left ?? 0) - viewport.x) / viewport.zoom,
      y: (clientY - (rect?.top ?? 0) - viewport.y) / viewport.zoom,
    };
  };

  const centre = (): Point => {
    const rect = board.current?.getBoundingClientRect();
    return toBoard(
      (rect?.left ?? 0) + (rect?.width ?? 0) / 2,
      (rect?.top ?? 0) + (rect?.height ?? 0) / 2,
    );
  };

  const add = (node: NewNode, at: Point = centre()) => {
    const added = addNode(canvas, node, at);
    change(added.canvas);
    setSelected([added.id]);
    if (node.kind === "text") {
      setEditing(added.id);
    }
  };

  const startPan = (event: PointerEvent) => {
    if (event.target !== event.currentTarget) {
      return;
    }
    board.current?.focus();
    setSelected([]);
    setEditing(null);
    setGesture({
      kind: "pan",
      start: { x: event.clientX, y: event.clientY },
      viewport,
    });
  };

  const startMove = (event: PointerEvent, node: CanvasNodeView) => {
    if (editing === node.id || event.button !== 0) {
      return;
    }
    event.stopPropagation();
    board.current?.focus();
    const ids = event.shiftKey
      ? [...new Set([...selected, node.id])]
      : selected.includes(node.id)
        ? selected
        : [node.id];
    setSelected(ids);
    setGesture({
      kind: "move",
      start: toBoard(event.clientX, event.clientY),
      ids: movingWith(canvas, ids),
      from: canvas,
    });
  };

  const startResize = (event: PointerEvent, node: CanvasNodeView) => {
    event.stopPropagation();
    setGesture({
      kind: "resize",
      start: toBoard(event.clientX, event.clientY),
      node,
    });
  };

  const startConnect = (event: PointerEvent, node: string, side: Side) => {
    event.stopPropagation();
    setGesture({
      kind: "connect",
      node,
      side,
      at: toBoard(event.clientX, event.clientY),
    });
  };

  const drag = (event: PointerEvent) => {
    if (gesture === null) {
      return;
    }
    const at = toBoard(event.clientX, event.clientY);
    switch (gesture.kind) {
      case "pan":
        setViewport({
          ...gesture.viewport,
          x: gesture.viewport.x + event.clientX - gesture.start.x,
          y: gesture.viewport.y + event.clientY - gesture.start.y,
        });
        break;
      case "move":
        change(
          moveNodes(canvas, gesture.from, gesture.ids, {
            x: at.x - gesture.start.x,
            y: at.y - gesture.start.y,
          }),
        );
        break;
      case "resize":
        change(
          resizeNode(
            canvas,
            gesture.node.id,
            gesture.node.width + at.x - gesture.start.x,
            gesture.node.height + at.y - gesture.start.y,
          ),
        );
        break;
      case "connect":
        setGesture({ ...gesture, at });
        break;
    }
  };

  const drop = (event: PointerEvent) => {
    if (gesture?.kind === "connect") {
      const target = document
        .elementFromPoint(event.clientX, event.clientY)
        ?.closest<HTMLElement>("[data-node]")?.dataset.node;
      const node = canvas.nodes.find((candidate) => candidate.id === target);
      if (node) {
        change(
          connect(
            canvas,
            { node: gesture.node, side: gesture.side },
            { node: node.id, side: nearestSide(node, gesture.at) },
          ),
        );
      }
    }
    setGesture(null);
  };

  const zoomBy = (factor: number, around: Point = centre()) => {
    const zoom = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, viewport.zoom * factor));
    setViewport({
      zoom,
      x: viewport.x + around.x * (viewport.zoom - zoom),
      y: viewport.y + around.y * (viewport.zoom - zoom),
    });
  };

  const wheel = (event: WheelEvent) => {
    if (event.ctrlKey || event.metaKey) {
      zoomBy(
        event.deltaY < 0 ? ZOOM_STEP : 1 / ZOOM_STEP,
        toBoard(event.clientX, event.clientY),
      );
    } else {
      setViewport({
        ...viewport,
        x: viewport.x - event.deltaX,
        y: viewport.y - event.deltaY,
      });
    }
  };

  const keyDown = (event: KeyboardEvent) => {
    if (editing !== null || event.target !== event.currentTarget) {
      return;
    }
    if (
      (event.key === "Delete" || event.key === "Backspace") &&
      selected.length > 0
    ) {
      event.preventDefault();
      change(removeItems(canvas, selected));
      setSelected([]);
    } else if (event.key === "Escape") {
      setSelected([]);
    }
  };

  const colorSelection = (color: string | null) => {
    let next = canvas;
    for (const id of selected) {
      next = canvas.nodes.some((node) => node.id === id)
        ? updateNode(next, id, { color })
        : updateEdge(next, id, { color });
    }
    change(next);
  };

  const nodes = new Map(canvas.nodes.map((node) => [node.id, node]));
  const connecting =
    gesture?.kind === "connect" ? nodes.get(gesture.node) : undefined;

  return (
    <section className={styles.view}>
      <div
        className={styles.toolbar}
        role="toolbar"
        aria-label={t("canvas.toolbar")}
      >
        <button type="button" onClick={() => add({ kind: "text", text: "" })}>
          {t("canvas.addCard")}
        </button>
        <button type="button" onClick={() => setAdding("file")}>
          {t("canvas.addFile")}
        </button>
        <button type="button" onClick={() => setAdding("link")}>
          {t("canvas.addLink")}
        </button>
        <button type="button" onClick={() => add({ kind: "group", label: "" })}>
          {t("canvas.addGroup")}
        </button>
        <span className={styles.separator} />
        <button
          type="button"
          aria-label={t("canvas.zoomOut")}
          onClick={() => zoomBy(1 / ZOOM_STEP)}
        >
          −
        </button>
        <button
          type="button"
          aria-label={t("canvas.resetZoom")}
          onClick={() => setViewport({ x: 0, y: 0, zoom: 1 })}
        >
          {Math.round(viewport.zoom * 100)}%
        </button>
        <button
          type="button"
          aria-label={t("canvas.zoomIn")}
          onClick={() => zoomBy(ZOOM_STEP)}
        >
          +
        </button>
        {selected.length > 0 && (
          <>
            <span className={styles.separator} />
            <button
              type="button"
              className={styles.swatch}
              aria-label={t("canvas.noColor")}
              onClick={() => colorSelection(null)}
            />
            {COLORS.map((color) => (
              <button
                key={color}
                type="button"
                className={styles.swatch}
                data-color={color}
                aria-label={t("canvas.color", { color })}
                onClick={() => colorSelection(color)}
              />
            ))}
            <button
              type="button"
              onClick={() => {
                change(removeItems(canvas, selected));
                setSelected([]);
              }}
            >
              {t("canvas.remove")}
            </button>
          </>
        )}
      </div>
      {adding !== null && (
        <AddForm
          kind={adding}
          files={files.map((entry) => entry.path)}
          onCancel={() => setAdding(null)}
          onAdd={(value) => {
            setAdding(null);
            add(
              adding === "file"
                ? { kind: "file", file: value }
                : { kind: "link", url: value },
            );
          }}
        />
      )}
      <div
        ref={board}
        className={styles.board}
        tabIndex={0}
        aria-label={t("canvas.board")}
        onPointerDown={startPan}
        onPointerMove={drag}
        onPointerUp={drop}
        onPointerCancel={() => setGesture(null)}
        onWheel={wheel}
        onKeyDown={keyDown}
        onDoubleClick={(event) => {
          if (event.target === event.currentTarget) {
            add(
              { kind: "text", text: "" },
              toBoard(event.clientX, event.clientY),
            );
          }
        }}
      >
        <div
          className={styles.layer}
          style={{
            transform: `translate(${viewport.x}px, ${viewport.y}px) scale(${viewport.zoom})`,
          }}
        >
          <svg className={styles.edges} aria-hidden={connecting === undefined}>
            <defs>
              <marker
                id={`arrow-${path}`}
                viewBox="0 0 10 10"
                refX="9"
                refY="5"
                markerWidth="8"
                markerHeight="8"
                orient="auto-start-reverse"
              >
                <path d="M 0 0 L 10 5 L 0 10 z" fill="context-stroke" />
              </marker>
            </defs>
            {canvas.edges.map((edge) => {
              const from = nodes.get(edge.fromNode);
              const to = nodes.get(edge.toNode);
              if (!from || !to) {
                return null;
              }
              const fromSide = sideOf(edge.fromSide) ?? facingSide(from, to);
              const toSide = sideOf(edge.toSide) ?? facingSide(to, from);
              const curve = edgeCurve(
                anchorOf(from, fromSide),
                fromSide,
                anchorOf(to, toSide),
                toSide,
              );
              return (
                <g
                  key={edge.id}
                  className={styles.edge}
                  data-color={edge.color ?? undefined}
                  data-selected={selected.includes(edge.id) || undefined}
                  style={customColor(edge.color)}
                  onPointerDown={(event) => {
                    event.stopPropagation();
                    board.current?.focus();
                    setSelected([edge.id]);
                  }}
                >
                  <path className={styles.hit} d={curve.path} />
                  <path d={curve.path} markerEnd={`url(#arrow-${path})`} />
                  {edge.label && (
                    <text x={curve.middle.x} y={curve.middle.y}>
                      {edge.label}
                    </text>
                  )}
                </g>
              );
            })}
            {connecting && gesture?.kind === "connect" && (
              <path
                className={styles.draft}
                d={
                  edgeCurve(
                    anchorOf(connecting, gesture.side),
                    gesture.side,
                    gesture.at,
                    gesture.side,
                  ).path
                }
              />
            )}
          </svg>
          {canvas.nodes.map((node) => (
            <div
              key={node.id}
              data-node={node.id}
              data-kind={node.kind}
              data-color={node.color ?? undefined}
              data-selected={selected.includes(node.id) || undefined}
              className={styles.node}
              style={{
                left: node.x,
                top: node.y,
                width: node.width,
                height: node.height,
                ...customColor(node.color),
              }}
              onPointerDown={(event) => startMove(event, node)}
              onDoubleClick={(event) => {
                event.stopPropagation();
                if (node.kind === "text" || node.kind === "group") {
                  setEditing(node.id);
                } else if (node.kind === "file" && node.file) {
                  followLink(node.file, linkTargetOf(event));
                }
              }}
            >
              <NodeContent
                node={node}
                editing={editing === node.id}
                onEdit={(changes) =>
                  change(updateNode(canvas, node.id, changes))
                }
                onDone={() => setEditing(null)}
              />
              {selected.includes(node.id) && (
                <>
                  {SIDES.map((side) => (
                    <span
                      key={side}
                      className={styles.connector}
                      data-side={side}
                      onPointerDown={(event) =>
                        startConnect(event, node.id, side)
                      }
                    />
                  ))}
                  <span
                    className={styles.resize}
                    aria-label={t("canvas.resize")}
                    onPointerDown={(event) => startResize(event, node)}
                  />
                </>
              )}
            </div>
          ))}
        </div>
        {canvas.nodes.length === 0 && (
          <p className={styles.empty}>{t("canvas.empty")}</p>
        )}
      </div>
    </section>
  );
}

function NodeContent({
  node,
  editing,
  onEdit,
  onDone,
}: {
  node: CanvasNodeView;
  editing: boolean;
  onEdit: (changes: Partial<CanvasNodeView>) => void;
  onDone: () => void;
}) {
  const { t } = useTranslation();
  switch (node.kind) {
    case "text":
      return editing ? (
        <textarea
          className={styles.editor}
          aria-label={t("canvas.cardText")}
          autoFocus
          value={node.text ?? ""}
          onChange={(event) => onEdit({ text: event.target.value })}
          onBlur={onDone}
          onKeyDown={(event) => event.key === "Escape" && onDone()}
          onPointerDown={(event) => event.stopPropagation()}
        />
      ) : (
        <div
          className={styles.text}
          dangerouslySetInnerHTML={{ __html: renderMarkdown(node.text ?? "") }}
        />
      );
    case "group":
      return editing ? (
        <input
          className={styles.label}
          aria-label={t("canvas.groupLabel")}
          autoFocus
          value={node.label ?? ""}
          onChange={(event) => onEdit({ label: event.target.value })}
          onBlur={onDone}
          onKeyDown={(event) =>
            (event.key === "Enter" || event.key === "Escape") && onDone()
          }
          onPointerDown={(event) => event.stopPropagation()}
        />
      ) : (
        <span className={styles.label}>{node.label}</span>
      );
    case "link":
      return (
        <div className={styles.link}>
          <button
            type="button"
            onPointerDown={(event) => event.stopPropagation()}
            onClick={() => node.url && void openUrl(node.url)}
          >
            {node.url}
          </button>
        </div>
      );
    default:
      return <FileContent file={node.file ?? ""} subpath={node.subpath} />;
  }
}

function FileContent({
  file,
  subpath,
}: {
  file: string;
  subpath: string | null;
}) {
  const url = useImages((state) => state.urls[file]);
  const image = isImage(file);

  useEffect(() => {
    if (image) {
      void reportingErrors(() => useImages.getState().resolve([file]));
    }
  }, [file, image]);

  if (image) {
    return url ? <img className={styles.image} src={url} alt={file} /> : null;
  }
  return (
    <div className={styles.file}>
      <EmbeddedNote
        target={file.replace(/\.md$/i, "")}
        subpath={subpath?.replace(/^#/, "") || undefined}
        depth={1}
        onFollow={followLink}
      />
    </div>
  );
}

function AddForm({
  kind,
  files,
  onAdd,
  onCancel,
}: {
  kind: "file" | "link";
  files: string[];
  onAdd: (value: string) => void;
  onCancel: () => void;
}) {
  const { t } = useTranslation();
  const [value, setValue] = useState("");
  const list = `canvas-files-${kind}`;
  return (
    <form
      className={styles.adding}
      onSubmit={(event) => {
        event.preventDefault();
        if (value.trim() !== "") {
          onAdd(value.trim());
        }
      }}
    >
      <input
        autoFocus
        aria-label={
          kind === "file" ? t("canvas.fileToAdd") : t("canvas.urlToAdd")
        }
        placeholder={kind === "file" ? t("canvas.fileToAdd") : "https://"}
        type={kind === "link" ? "url" : "text"}
        list={kind === "file" ? list : undefined}
        value={value}
        onChange={(event) => setValue(event.target.value)}
        onKeyDown={(event) => event.key === "Escape" && onCancel()}
      />
      {kind === "file" && (
        <datalist id={list}>
          {files.map((file) => (
            <option key={file} value={file} />
          ))}
        </datalist>
      )}
      <button type="submit">{t("canvas.add")}</button>
      <button type="button" onClick={onCancel}>
        {t("common.cancel")}
      </button>
    </form>
  );
}

function customColor(color: string | null): Record<string, string> {
  return color?.startsWith("#") ? { "--canvas-color": color } : {};
}
