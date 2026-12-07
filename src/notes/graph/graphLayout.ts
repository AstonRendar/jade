import type { GraphView } from "../../shared/bindings/GraphView";

export type Point = { x: number; y: number };

const MAX_ITERATIONS = 300;
const WORK_BUDGET = 3e7;
const SPACING = 60;

export function layoutGraph(count: number, links: [number, number][]): Point[] {
  const points: Point[] = Array.from({ length: count }, (_, index) => {
    const angle = index * 2.399963;
    const radius = SPACING * Math.sqrt(index + 1);
    return { x: radius * Math.cos(angle), y: radius * Math.sin(angle) };
  });
  const iterations = Math.max(
    30,
    Math.min(MAX_ITERATIONS, Math.floor(WORK_BUDGET / (count * count + 1))),
  );
  for (let step = 0; step < iterations; step++) {
    const cooling = 1 - step / iterations;
    const forces = points.map(() => ({ x: 0, y: 0 }));
    for (let i = 0; i < count; i++) {
      for (let j = i + 1; j < count; j++) {
        push(
          points,
          forces,
          i,
          j,
          (distance) => (SPACING * SPACING) / distance,
        );
      }
    }
    for (const [source, target] of links) {
      push(
        points,
        forces,
        source,
        target,
        (distance) => -(distance * distance) / SPACING,
      );
    }
    points.forEach((point, index) => {
      const force = forces[index] ?? { x: 0, y: 0 };
      const gravity = 0.02;
      force.x -= point.x * gravity;
      force.y -= point.y * gravity;
      const length = Math.hypot(force.x, force.y) || 1;
      const move = Math.min(length, SPACING * cooling);
      point.x += (force.x / length) * move;
      point.y += (force.y / length) * move;
    });
  }
  return points;
}

export function localGraph(
  graph: GraphView,
  id: string,
  depth: number,
): GraphView {
  const start = graph.nodes.findIndex((node) => node.id === id);
  if (start < 0) {
    return { nodes: [], links: [] };
  }
  const reached = new Set([start]);
  let frontier = [start];
  for (let level = 0; level < depth; level++) {
    const next: number[] = [];
    for (const [source, target] of graph.links) {
      for (const [from, to] of [
        [source, target],
        [target, source],
      ] as const) {
        if (frontier.includes(from) && !reached.has(to)) {
          reached.add(to);
          next.push(to);
        }
      }
    }
    frontier = next;
  }
  const kept = [...reached].sort((left, right) => left - right);
  const position = new Map(kept.map((index, at) => [index, at]));
  return {
    nodes: kept
      .map((index) => graph.nodes[index])
      .filter((node) => node !== undefined),
    links: graph.links.flatMap(([source, target]) => {
      const from = position.get(source);
      const to = position.get(target);
      return from === undefined || to === undefined
        ? []
        : [[from, to] as [number, number]];
    }),
  };
}

function push(
  points: Point[],
  forces: Point[],
  i: number,
  j: number,
  strength: (distance: number) => number,
) {
  const a = points[i];
  const b = points[j];
  const fa = forces[i];
  const fb = forces[j];
  if (!a || !b || !fa || !fb) {
    return;
  }
  const dx = a.x - b.x;
  const dy = a.y - b.y;
  const distance = Math.max(Math.hypot(dx, dy), 0.01);
  const magnitude = strength(distance) / distance;
  fa.x += dx * magnitude;
  fa.y += dy * magnitude;
  fb.x -= dx * magnitude;
  fb.y -= dy * magnitude;
}
