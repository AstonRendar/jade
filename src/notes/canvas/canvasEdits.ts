import type { CanvasEdgeView } from "../../shared/bindings/CanvasEdgeView";
import type { CanvasNodeView } from "../../shared/bindings/CanvasNodeView";
import type { CanvasView } from "../../shared/bindings/CanvasView";

export type Side = "top" | "right" | "bottom" | "left";
export type Point = { x: number; y: number };
export type NewNode = Pick<CanvasNodeView, "kind"> &
  Partial<Omit<CanvasNodeView, "id" | "kind">>;

export const MIN_WIDTH = 60;
export const MIN_HEIGHT = 40;
const TEXT_SIZE = { width: 250, height: 60 };
const DEFAULT_SIZE: Record<string, { width: number; height: number }> = {
  text: TEXT_SIZE,
  file: { width: 400, height: 400 },
  link: { width: 400, height: 120 },
  group: { width: 500, height: 400 },
};

/** A random 16-digit hexadecimal id, as Obsidian writes them. */
export function newId(): string {
  const digits = new Uint8Array(8);
  crypto.getRandomValues(digits);
  return [...digits]
    .map((digit) => digit.toString(16).padStart(2, "0"))
    .join("");
}

/** Adds a node centred on a point; groups go first so they stay behind the other cards. */
export function addNode(
  canvas: CanvasView,
  node: NewNode,
  centre: Point,
): { canvas: CanvasView; id: string } {
  const size = DEFAULT_SIZE[node.kind] ?? TEXT_SIZE;
  const width = node.width ?? size.width;
  const height = node.height ?? size.height;
  const id = newId();
  const added: CanvasNodeView = {
    text: null,
    file: null,
    subpath: null,
    url: null,
    label: null,
    color: null,
    ...node,
    id,
    x: Math.round(centre.x - width / 2),
    y: Math.round(centre.y - height / 2),
    width,
    height,
  };
  const nodes =
    added.kind === "group"
      ? [added, ...canvas.nodes]
      : [...canvas.nodes, added];
  return { canvas: { ...canvas, nodes }, id };
}

/** The ids to move with the given ones: every card inside a moved group comes along. */
export function movingWith(canvas: CanvasView, ids: string[]): string[] {
  const moving = new Set(ids);
  for (const group of canvas.nodes) {
    if (group.kind === "group" && moving.has(group.id)) {
      for (const node of canvas.nodes) {
        if (node.id !== group.id && inside(node, group)) {
          moving.add(node.id);
        }
      }
    }
  }
  return [...moving];
}

export function moveNodes(
  canvas: CanvasView,
  from: CanvasView,
  ids: string[],
  delta: Point,
): CanvasView {
  const moving = new Set(ids);
  const original = new Map(from.nodes.map((node) => [node.id, node]));
  return {
    ...canvas,
    nodes: canvas.nodes.map((node) => {
      const start = original.get(node.id);
      return moving.has(node.id) && start
        ? {
            ...node,
            x: Math.round(start.x + delta.x),
            y: Math.round(start.y + delta.y),
          }
        : node;
    }),
  };
}

export function resizeNode(
  canvas: CanvasView,
  id: string,
  width: number,
  height: number,
): CanvasView {
  return updateNode(canvas, id, {
    width: Math.max(MIN_WIDTH, Math.round(width)),
    height: Math.max(MIN_HEIGHT, Math.round(height)),
  });
}

export function updateNode(
  canvas: CanvasView,
  id: string,
  changes: Partial<CanvasNodeView>,
): CanvasView {
  return {
    ...canvas,
    nodes: canvas.nodes.map((node) =>
      node.id === id ? { ...node, ...changes } : node,
    ),
  };
}

export function updateEdge(
  canvas: CanvasView,
  id: string,
  changes: Partial<CanvasEdgeView>,
): CanvasView {
  return {
    ...canvas,
    edges: canvas.edges.map((edge) =>
      edge.id === id ? { ...edge, ...changes } : edge,
    ),
  };
}

/** Removes nodes and edges by id, and the edges of removed nodes. */
export function removeItems(canvas: CanvasView, ids: string[]): CanvasView {
  const removed = new Set(ids);
  return {
    nodes: canvas.nodes.filter((node) => !removed.has(node.id)),
    edges: canvas.edges.filter(
      (edge) =>
        !removed.has(edge.id) &&
        !removed.has(edge.fromNode) &&
        !removed.has(edge.toNode),
    ),
  };
}

export function connect(
  canvas: CanvasView,
  from: { node: string; side: Side },
  to: { node: string; side: Side },
): CanvasView {
  if (from.node === to.node) {
    return canvas;
  }
  const edge: CanvasEdgeView = {
    id: newId(),
    fromNode: from.node,
    fromSide: from.side,
    toNode: to.node,
    toSide: to.side,
    label: null,
    color: null,
  };
  return { ...canvas, edges: [...canvas.edges, edge] };
}

export function anchorOf(node: CanvasNodeView, side: Side): Point {
  const centre = centreOf(node);
  switch (side) {
    case "top":
      return { x: centre.x, y: node.y };
    case "bottom":
      return { x: centre.x, y: node.y + node.height };
    case "left":
      return { x: node.x, y: centre.y };
    case "right":
      return { x: node.x + node.width, y: centre.y };
  }
}

/** The side of a node closest to a point. */
export function nearestSide(node: CanvasNodeView, point: Point): Side {
  const sides: Side[] = ["top", "right", "bottom", "left"];
  return sides.reduce((best, side) =>
    distance(anchorOf(node, side), point) <
    distance(anchorOf(node, best), point)
      ? side
      : best,
  );
}

/** The side of `from` facing `to`, for edges saved without sides. */
export function facingSide(from: CanvasNodeView, to: CanvasNodeView): Side {
  return nearestSide(from, centreOf(to));
}

/** A cubic curve leaving and entering the nodes square to their sides. */
export function edgeCurve(
  from: Point,
  fromSide: Side,
  to: Point,
  toSide: Side,
): { path: string; middle: Point } {
  const reach = Math.max(40, distance(from, to) / 3);
  const c1 = push(from, fromSide, reach);
  const c2 = push(to, toSide, reach);
  return {
    path: `M ${from.x} ${from.y} C ${c1.x} ${c1.y}, ${c2.x} ${c2.y}, ${to.x} ${to.y}`,
    middle: {
      x: (from.x + 3 * c1.x + 3 * c2.x + to.x) / 8,
      y: (from.y + 3 * c1.y + 3 * c2.y + to.y) / 8,
    },
  };
}

export function sideOf(side: string | null): Side | null {
  return side === "top" ||
    side === "right" ||
    side === "bottom" ||
    side === "left"
    ? side
    : null;
}

function inside(node: CanvasNodeView, group: CanvasNodeView): boolean {
  return (
    node.x >= group.x &&
    node.y >= group.y &&
    node.x + node.width <= group.x + group.width &&
    node.y + node.height <= group.y + group.height
  );
}

function centreOf(node: CanvasNodeView): Point {
  return { x: node.x + node.width / 2, y: node.y + node.height / 2 };
}

function distance(a: Point, b: Point): number {
  return Math.hypot(a.x - b.x, a.y - b.y);
}

function push(point: Point, side: Side, by: number): Point {
  switch (side) {
    case "top":
      return { x: point.x, y: point.y - by };
    case "bottom":
      return { x: point.x, y: point.y + by };
    case "left":
      return { x: point.x - by, y: point.y };
    case "right":
      return { x: point.x + by, y: point.y };
  }
}
