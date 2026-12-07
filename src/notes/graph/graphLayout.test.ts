import { describe, expect, it } from "vitest";
import type { GraphView } from "../../shared/bindings/GraphView";
import { layoutGraph, localGraph } from "./graphLayout";

const GRAPH: GraphView = {
  nodes: [
    { id: "a.md", resolved: true },
    { id: "b.md", resolved: true },
    { id: "c.md", resolved: true },
    { id: "d.md", resolved: true },
    { id: "Falta", resolved: false },
  ],
  links: [
    [0, 1],
    [1, 2],
    [2, 3],
    [0, 4],
  ],
};

describe("graph layout", () => {
  it("places linked notes closer than unlinked ones, the same way every time", () => {
    // Arrange
    const distance = (
      points: { x: number; y: number }[],
      from: number,
      to: number,
    ) =>
      Math.hypot(
        (points[from]?.x ?? 0) - (points[to]?.x ?? 0),
        (points[from]?.y ?? 0) - (points[to]?.y ?? 0),
      );

    // Act
    const points = layoutGraph(GRAPH.nodes.length, GRAPH.links);
    const again = layoutGraph(GRAPH.nodes.length, GRAPH.links);

    // Assert
    expect(points).toEqual(again);
    expect(points.every(({ x, y }) => Number.isFinite(x + y))).toBe(true);
    expect(distance(points, 0, 1)).toBeLessThan(distance(points, 0, 3));
  });

  it("keeps the notes within a number of links of the open one", () => {
    // Arrange
    // Act
    const near = localGraph(GRAPH, "b.md", 1);
    const wider = localGraph(GRAPH, "b.md", 2);

    // Assert
    expect(near.nodes.map((node) => node.id)).toEqual(["a.md", "b.md", "c.md"]);
    expect(near.links).toEqual([
      [0, 1],
      [1, 2],
    ]);
    expect(wider.nodes.map((node) => node.id)).toEqual([
      "a.md",
      "b.md",
      "c.md",
      "d.md",
      "Falta",
    ]);
  });
});
