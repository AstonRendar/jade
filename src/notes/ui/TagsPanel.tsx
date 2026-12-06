import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { TagView } from "../../shared/bindings/TagView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useSearch } from "../store/searchStore";
import { useVault } from "../store/vaultStore";
import styles from "./SidePanel.module.css";
import { tagTree, type TagNode } from "./tagTree";

export function TagsPanel() {
  const { t } = useTranslation();
  const entries = useVault((state) => state.entries);
  const [tags, setTags] = useState<TagView[]>([]);

  useEffect(() => {
    void reportingErrors(async () => setTags(await notesGateway.listTags()));
  }, [entries]);

  if (tags.length === 0) {
    return <p className={styles.empty}>{t("tags.empty")}</p>;
  }
  return <TagList nodes={tagTree(tags)} depth={0} />;
}

function TagList({ nodes, depth }: { nodes: TagNode[]; depth: number }) {
  return (
    <ul className={styles.list} role={depth === 0 ? "tree" : "group"}>
      {nodes.map((node) => (
        <TagItem key={node.path} node={node} depth={depth} />
      ))}
    </ul>
  );
}

function TagItem({ node, depth }: { node: TagNode; depth: number }) {
  const [open, setOpen] = useState(false);
  const nested = node.children.length > 0;
  return (
    <li role="treeitem" aria-expanded={nested ? open : undefined}>
      <div className={styles.tagRow} style={{ paddingInlineStart: depth * 14 }}>
        {nested ? (
          <button
            type="button"
            className={styles.toggle}
            aria-label={node.path}
            onClick={() => setOpen(!open)}
          >
            {open ? "▾" : "▸"}
          </button>
        ) : (
          <span className={styles.toggle} />
        )}
        <button
          type="button"
          className={styles.tag}
          onClick={() => useSearch.getState().show(`#${node.path}`)}
        >
          #{node.name}
        </button>
        <span className={styles.count}>{node.count}</span>
      </div>
      {nested && open && <TagList nodes={node.children} depth={depth + 1} />}
    </li>
  );
}
