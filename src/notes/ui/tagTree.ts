import type { TagView } from "../../shared/bindings/TagView";

export type TagNode = {
  name: string;
  path: string;
  count: number;
  children: TagNode[];
};

export function tagTree(tags: TagView[]): TagNode[] {
  const roots: TagNode[] = [];
  for (const tag of tags) {
    let level = roots;
    const parts = tag.name.split("/");
    parts.forEach((part, index) => {
      const path = parts.slice(0, index + 1).join("/");
      let node = level.find(
        (candidate) => candidate.name.toLowerCase() === part.toLowerCase(),
      );
      if (!node) {
        node = { name: part, path, count: 0, children: [] };
        level.push(node);
      }
      node.count += tag.count;
      level = node.children;
    });
  }
  return roots;
}
