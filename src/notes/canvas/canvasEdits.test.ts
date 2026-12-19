import { describe, expect, it } from "vitest";
import type { CanvasNodeView } from "../../shared/bindings/CanvasNodeView";
import type { CanvasView } from "../../shared/bindings/CanvasView";
import {
  addNode,
  connect,
  edgeCurve,
  facingSide,
  moveNodes,
  movingWith,
  nearestSide,
  newId,
  removeItems,
  resizeNode,
} from "./canvasEdits";

describe("canvas edits", () => {
  it("adds cards centred on a point, groups behind the rest", () => {
    // Arrange
    const canvas = board([card("a", 0, 0)]);

    // Act
    const text = addNode(
      canvas,
      { kind: "text", text: "Hi" },
      { x: 125, y: 30 },
    );
    const group = addNode(text.canvas, { kind: "group" }, { x: 0, y: 0 });

    // Assert
    expect(text.canvas.nodes[1]).toMatchObject({
      kind: "text",
      text: "Hi",
      x: 0,
      y: 0,
      width: 250,
      height: 60,
    });
    expect(group.canvas.nodes.map((node) => node.kind)).toEqual([
      "group",
      "text",
      "text",
    ]);
    expect(newId()).toMatch(/^[0-9a-f]{16}$/);
  });

  it("moves the cards inside a moved group with it", () => {
    // Arrange
    const canvas = board([
      { ...card("g", 0, 0), kind: "group", width: 500, height: 400 },
      card("inside", 10, 10),
      card("outside", 600, 0),
    ]);

    // Act
    const ids = movingWith(canvas, ["g"]);
    const moved = moveNodes(canvas, canvas, ids, { x: 20.4, y: -5 });

    // Assert
    expect(moved.nodes.map((node) => [node.id, node.x, node.y])).toEqual([
      ["g", 20, -5],
      ["inside", 30, 5],
      ["outside", 600, 0],
    ]);
  });

  it("keeps cards at a minimum size", () => {
    // Act
    const resized = resizeNode(board([card("a", 0, 0)]), "a", 10, 500.6);

    // Assert
    expect(resized.nodes[0]).toMatchObject({ width: 60, height: 501 });
  });

  it("connects two cards and removes a card with its edges", () => {
    // Arrange
    const canvas = board([
      card("a", 0, 0),
      card("b", 400, 0),
      card("c", 0, 300),
    ]);

    // Act
    const joined = connect(
      connect(
        canvas,
        { node: "a", side: "right" },
        { node: "b", side: "left" },
      ),
      { node: "b", side: "bottom" },
      { node: "c", side: "top" },
    );
    const looped = connect(
      joined,
      { node: "a", side: "top" },
      { node: "a", side: "left" },
    );
    const removed = removeItems(joined, ["a"]);

    // Assert
    expect(joined.edges.map((edge) => [edge.fromNode, edge.toNode])).toEqual([
      ["a", "b"],
      ["b", "c"],
    ]);
    expect(looped).toBe(joined);
    expect(removed.nodes.map((node) => node.id)).toEqual(["b", "c"]);
    expect(removed.edges.map((edge) => edge.toNode)).toEqual(["c"]);
  });

  it("finds the sides edges leave from and curves between them", () => {
    // Arrange
    const left = card("a", 0, 0);
    const right = card("b", 400, 0);

    // Act
    const side = nearestSide(left, { x: 260, y: 30 });
    const facing = [facingSide(left, right), facingSide(right, left)];
    const curve = edgeCurve({ x: 0, y: 0 }, "right", { x: 120, y: 0 }, "left");

    // Assert
    expect(side).toBe("right");
    expect(facing).toEqual(["right", "left"]);
    expect(curve.path).toBe("M 0 0 C 40 0, 80 0, 120 0");
    expect(curve.middle).toEqual({ x: 60, y: 0 });
  });
});

function board(nodes: CanvasNodeView[]): CanvasView {
  return { nodes, edges: [] };
}

function card(id: string, x: number, y: number): CanvasNodeView {
  return {
    id,
    kind: "text",
    text: "",
    file: null,
    subpath: null,
    url: null,
    label: null,
    x,
    y,
    width: 250,
    height: 60,
    color: null,
  };
}
