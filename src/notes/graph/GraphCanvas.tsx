import {
  useMemo,
  useRef,
  useState,
  type PointerEvent,
  type WheelEvent,
} from "react";
import type { GraphView } from "../../shared/bindings/GraphView";
import { layoutGraph } from "./graphLayout";
import styles from "./Graph.module.css";

type GraphCanvasProps = {
  graph: GraphView;
  current?: string | null;
  onOpen: (id: string) => void;
};

const PADDING = 40;
const MIN_SPAN = 220;
const MIN_ZOOM = 0.2;
const MAX_ZOOM = 5;

export function GraphCanvas({ graph, current, onOpen }: GraphCanvasProps) {
  const points = useMemo(
    () => layoutGraph(graph.nodes.length, graph.links),
    [graph],
  );
  const degree = useMemo(() => {
    const counts = graph.nodes.map(() => 0);
    for (const [source, target] of graph.links) {
      counts[source] = (counts[source] ?? 0) + 1;
      counts[target] = (counts[target] ?? 0) + 1;
    }
    return counts;
  }, [graph]);
  const [view, setView] = useState({ x: 0, y: 0, zoom: 1 });
  const [hovered, setHovered] = useState<number | null>(null);
  const drag = useRef<{ x: number; y: number } | null>(null);

  const xs = points.map((point) => point.x);
  const ys = points.map((point) => point.y);
  const [left, width] = span(xs);
  const [top, height] = span(ys);

  const neighbours = new Set<number>();
  if (hovered !== null) {
    for (const [source, target] of graph.links) {
      if (source === hovered) neighbours.add(target);
      if (target === hovered) neighbours.add(source);
    }
  }
  const dimmed = (index: number) =>
    hovered !== null && index !== hovered && !neighbours.has(index);

  const zoom = (event: WheelEvent<SVGSVGElement>) => {
    const factor = Math.exp(-event.deltaY / 400);
    setView((current) => ({
      ...current,
      zoom: Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, current.zoom * factor)),
    }));
  };
  const startDrag = (event: PointerEvent<SVGSVGElement>) => {
    if (event.target === event.currentTarget) {
      drag.current = { x: event.clientX, y: event.clientY };
      event.currentTarget.setPointerCapture?.(event.pointerId);
    }
  };
  const moveDrag = (event: PointerEvent<SVGSVGElement>) => {
    const start = drag.current;
    if (!start) {
      return;
    }
    drag.current = { x: event.clientX, y: event.clientY };
    setView((current) => ({
      ...current,
      x: current.x + (event.clientX - start.x) / current.zoom,
      y: current.y + (event.clientY - start.y) / current.zoom,
    }));
  };

  return (
    <svg
      className={styles.canvas}
      viewBox={`${left} ${top} ${width} ${height}`}
      onWheel={zoom}
      onPointerDown={startDrag}
      onPointerMove={moveDrag}
      onPointerUp={() => (drag.current = null)}
    >
      <g
        transform={`scale(${view.zoom}) translate(${view.x} ${view.y})`}
        style={{
          transformOrigin: `${left + width / 2}px ${top + height / 2}px`,
        }}
      >
        {graph.links.map(([source, target]) => (
          <line
            key={`${source}-${target}`}
            className={
              dimmed(source) || dimmed(target) ? styles.dimmedLink : styles.link
            }
            x1={points[source]?.x}
            y1={points[source]?.y}
            x2={points[target]?.x}
            y2={points[target]?.y}
          />
        ))}
        {graph.nodes.map((node, index) => {
          const point = points[index] ?? { x: 0, y: 0 };
          const title = titleOf(node.id);
          const classes = [
            styles.node,
            node.resolved ? "" : styles.unresolved,
            node.id === current ? styles.current : "",
            dimmed(index) ? styles.dimmed : "",
          ].join(" ");
          return (
            <g
              key={node.id}
              role="button"
              aria-label={title}
              tabIndex={node.resolved ? 0 : -1}
              className={classes}
              transform={`translate(${point.x} ${point.y})`}
              onPointerEnter={() => setHovered(index)}
              onPointerLeave={() => setHovered(null)}
              onClick={() => node.resolved && onOpen(node.id)}
              onKeyDown={(event) =>
                event.key === "Enter" && node.resolved && onOpen(node.id)
              }
            >
              <circle r={4 + Math.sqrt(degree[index] ?? 0) * 2} />
              <text y={18}>{title}</text>
            </g>
          );
        })}
      </g>
    </svg>
  );
}

function span(values: number[]): [number, number] {
  const low = Math.min(0, ...values) - PADDING;
  const high = Math.max(0, ...values) + PADDING;
  const size = Math.max(high - low, MIN_SPAN);
  return [(low + high - size) / 2, size];
}

function titleOf(id: string): string {
  return id.slice(id.lastIndexOf("/") + 1).replace(/\.md$/i, "");
}
