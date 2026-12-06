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
    let parent = "";
    for (const part of tag.name.split("/")) {
      let node = level.find(
        (candidate) => candidate.name.toLowerCase() === part.toLowerCase(),
      );
      if (!node) {
        node = {
          name: part,
          path: parent === "" ? part : `${parent}/${part}`,
          count: 0,
          children: [],
        };
        level.push(node);
      }
      node.count += tag.count;
      parent = node.path;
      level = node.children;
    }
  }
  return roots;
}
