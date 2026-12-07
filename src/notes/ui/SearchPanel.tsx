import type { SearchOrderView } from "../../shared/bindings/SearchOrderView";
import { useEffect, useState, type MouseEvent, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { SearchHitView } from "../../shared/bindings/SearchHitView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { isBase } from "../bases/isBase";
import { isImage } from "../images/imageFiles";
import { notesGateway } from "../gateway/notesGateway";
import { useBookmarks } from "../store/bookmarkStore";
import { useSearch } from "../store/searchStore";
import { useVault } from "../store/vaultStore";
import { fuzzyMatch } from "./fuzzyMatch";
import styles from "./SearchPanel.module.css";

const SEARCH_DELAY_MS = 200;
const CONTEXT_BEFORE_MATCH = 24;
const MAX_FILES = 50;

type FileResult = {
  path: string;
  name: string;
  folder: string;
  positions: number[];
};

type HitGroup = { path: string; hits: SearchHitView[] };

const SEARCH_ORDERS: SearchOrderView[] = [
  "fileName",
  "fileNameReverse",
  "modifiedNewest",
  "modifiedOldest",
  "createdNewest",
  "createdOldest",
];

export function SearchPanel() {
  const { t } = useTranslation();
  const entries = useVault((state) => state.entries);
  const query = useSearch((state) => state.query);
  const setQuery = useSearch((state) => state.setQuery);
  const order = useSearch((state) => state.order);
  const [found, setFound] = useState<{
    query: string;
    order: SearchOrderView;
    hits: SearchHitView[];
  }>({ query: "", order, hits: [] });

  useEffect(() => {
    if (query.trim() === "") {
      return;
    }
    const timer = setTimeout(() => {
      void reportingErrors(async () =>
        setFound({
          query,
          order,
          hits: await notesGateway.search(query, order),
        }),
      );
    }, SEARCH_DELAY_MS);
    return () => clearTimeout(timer);
  }, [query, order]);

  const searching = query.trim() !== "";
  const files = searching
    ? matchingFiles(
        entries
          .filter(
            (entry) =>
              entry.kind === "note" ||
              isBase(entry.path) ||
              isImage(entry.path),
          )
          .map((entry) => entry.path),
        query,
      )
    : [];
  const loading = searching && (found.query !== query || found.order !== order);
  const groups = searching && !loading ? groupByFile(found.hits) : [];

  return (
    <section className={styles.panel} aria-label={t("search.title")}>
      <div className={styles.searchBar}>
        <input
          className={styles.input}
          type="search"
          autoFocus
          value={query}
          placeholder={t("search.placeholder")}
          aria-label={t("search.placeholder")}
          onChange={(event) => setQuery(event.currentTarget.value)}
          onKeyDown={(event) => {
            if (event.key === "Escape") {
              useSearch.getState().close();
            } else if (event.key === "Enter" && files[0]) {
              open(files[0].path, event.metaKey || event.ctrlKey);
            }
          }}
        />
        {query.trim() !== "" && (
          <button
            type="button"
            className={styles.bookmark}
            title={t("bookmarks.addSearch")}
            aria-label={t("bookmarks.addSearch")}
            onClick={() =>
              void reportingErrors(() =>
                useBookmarks
                  .getState()
                  .add({ kind: "search", target: query.trim(), subpath: null }),
              )
            }
          >
            🔖
          </button>
        )}
      </div>
      <div className={styles.results}>
        {searching && (
          <>
            <h3 className={styles.heading}>
              {t("search.files")}
              <span className={styles.count}>{files.length}</span>
            </h3>
            <ul className={styles.list}>
              {files.map((file) => (
                <li key={file.path}>
                  <button
                    type="button"
                    className={styles.file}
                    title={file.path}
                    onClick={(event) => openFrom(event, file.path)}
                  >
                    <span className={styles.name}>
                      {highlightPositions(file.name, file.positions)}
                    </span>
                    {file.folder && (
                      <span className={styles.folder}>{file.folder}</span>
                    )}
                  </button>
                </li>
              ))}
            </ul>
            <h3 className={styles.heading}>
              {t("search.content")}
              <select
                className={styles.order}
                aria-label={t("search.order.label")}
                value={order}
                onChange={(event) =>
                  useSearch
                    .getState()
                    .setOrder(event.currentTarget.value as SearchOrderView)
                }
              >
                {SEARCH_ORDERS.map((option) => (
                  <option key={option} value={option}>
                    {t(`search.order.${option}`)}
                  </option>
                ))}
              </select>
              {loading ? (
                <span className={styles.count}>{t("search.searching")}</span>
              ) : (
                <span className={styles.count}>
                  {groups.reduce(
                    (total, group) => total + group.hits.length,
                    0,
                  )}
                </span>
              )}
            </h3>
            {groups.map((group) => (
              <div key={group.path} className={styles.group}>
                <button
                  type="button"
                  className={styles.groupTitle}
                  title={group.path}
                  onClick={(event) => openFrom(event, group.path)}
                >
                  {titleOf(group.path)}
                  <span className={styles.count}>{group.hits.length}</span>
                </button>
                <ul className={styles.list}>
                  {group.hits.map((hit) => (
                    <li key={hit.line}>
                      <button
                        type="button"
                        className={styles.hit}
                        onClick={(event) => openFrom(event, group.path)}
                      >
                        {highlightText(hit.text, query)}
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
            ))}
          </>
        )}
        {!searching && <p className={styles.hint}>{t("search.hint")}</p>}
      </div>
    </section>
  );
}

function openFrom(event: MouseEvent, path: string) {
  open(path, event.metaKey || event.ctrlKey);
}

function open(path: string, inNewTab: boolean) {
  if (inNewTab) {
    useVault.getState().openInNewTab(path);
  } else {
    useVault.getState().select(path);
  }
}

export function matchingFiles(paths: string[], query: string): FileResult[] {
  return paths
    .flatMap((path) => {
      const name = titleOf(path);
      const byName = fuzzyMatch(query, name);
      const byPath =
        byName || !query.includes("/") ? null : fuzzyMatch(query, path);
      if (!byName && !byPath) {
        return [];
      }
      const score = byName ? byName.score + 100 : (byPath?.score ?? 0);
      const folder = path.includes("/")
        ? path.slice(0, path.lastIndexOf("/"))
        : "";
      return [
        { path, name, folder, positions: byName?.positions ?? [], score },
      ];
    })
    .sort((a, b) => b.score - a.score || a.name.localeCompare(b.name))
    .slice(0, MAX_FILES)
    .map(({ path, name, folder, positions }) => ({
      path,
      name,
      folder,
      positions,
    }));
}

function groupByFile(hits: SearchHitView[]): HitGroup[] {
  const groups: HitGroup[] = [];
  for (const hit of hits) {
    if (hit.line === 0) {
      continue;
    }
    const group = groups.find((candidate) => candidate.path === hit.path);
    if (group) {
      group.hits.push(hit);
    } else {
      groups.push({ path: hit.path, hits: [hit] });
    }
  }
  return groups;
}

function highlightPositions(text: string, positions: number[]): ReactNode[] {
  const marked = new Set(positions);
  return [...text].map((character, index) =>
    marked.has(index) ? <mark key={index}>{character}</mark> : character,
  );
}

function highlightText(text: string, query: string): ReactNode[] {
  const words = searchedWords(query);
  if (words.length === 0) {
    return [text];
  }
  const pattern = new RegExp(
    words.map((word) => word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|"),
    "giu",
  );
  const first = text.search(pattern);
  const shown =
    first > CONTEXT_BEFORE_MATCH
      ? `…${text.slice(first - CONTEXT_BEFORE_MATCH)}`
      : text;
  const parts: ReactNode[] = [];
  let from = 0;
  for (const match of shown.matchAll(pattern)) {
    parts.push(
      shown.slice(from, match.index),
      <mark key={match.index}>{match[0]}</mark>,
    );
    from = match.index + match[0].length;
  }
  parts.push(shown.slice(from));
  return parts;
}

export function searchedWords(query: string): string[] {
  const words: string[] = [];
  for (const match of query.matchAll(/(-?)(?:"([^"]+)"|([^\s()]+))/g)) {
    const phrase = (match[2] ?? match[3] ?? "").replace(
      /^(match-case|ignore-case|block|line|section|content):/,
      "",
    );
    const operator = /^[\w-]+:|^\[|^\/|^OR$/.test(phrase);
    if (match[1] === "" && phrase !== "" && !operator) {
      words.push(phrase);
    }
  }
  return words;
}

function titleOf(path: string): string {
  return path.slice(path.lastIndexOf("/") + 1).replace(/\.md$/i, "");
}
