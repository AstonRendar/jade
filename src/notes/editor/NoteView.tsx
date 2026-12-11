import { useContext, useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { NotePropertiesView } from "../../shared/bindings/NotePropertiesView";
import type { PropertyTypeView } from "../../shared/bindings/PropertyTypeView";
import type { PropertyView } from "../../shared/bindings/PropertyView";
import { Icon } from "../../shared/ui/Icon";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { pastedImageName } from "../images/imageFiles";
import { PropertiesPanel } from "../properties/PropertiesPanel";
import { findFileBookmark, useBookmarks } from "../store/bookmarkStore";
import { usePropertiesDisplay } from "../store/propertiesDisplayStore";
import { useReveal } from "../store/revealStore";
import { useSearch } from "../store/searchStore";
import { localDate } from "../ui/datedNote";
import { readFolds, writeFolds } from "./foldMemory";
import { flipTask } from "./taskLists";
import { TemplatePicker } from "./TemplatePicker";
import { useImages } from "../store/imageStore";
import { useEditorCommands } from "../store/editorCommandStore";
import { PaneContext, useEditor } from "../store/editorStore";
import { usePropertyCatalog } from "../store/propertyStore";
import { useVault } from "../store/vaultStore";
import { followLink } from "../ui/followLink";
import { EditorMenu } from "./EditorMenu";
import { HoverPreview } from "./HoverPreview";
import {
  MarkdownEditor,
  type EditorMenuRequest,
  type Selection,
} from "./MarkdownEditor";
import { PromptDialog } from "../../shared/ui/Dialog";
import { canRecord } from "../recorder/recording";
import { useRecorder } from "../recorder/recorderStore";
import { ExportPdfDialog } from "../export/ExportPdfDialog";
import { SlidesView } from "../slides/SlidesView";
import { conflictOriginal } from "../../sync/merge/conflictMerge";
import conflictStyles from "../../sync/ui/ConflictMerge.module.css";
import { ConflictMergeDialog } from "../../sync/ui/ConflictMergeDialog";
import styles from "./NoteView.module.css";
import { bodyOf, countWords, subpathLine } from "./outline";
import { Preview } from "./Preview";

type Mode = "edit" | "preview";
type Head = NotePropertiesView & { content: string };

export function NoteView() {
  const { t } = useTranslation();
  const pane = useContext(PaneContext);
  const path = useEditor((state) => state.path);
  const draft = useEditor((state) => state.draft);
  const edit = useEditor((state) => state.edit);
  const entries = useVault((state) => state.entries);
  const vault = useVault((state) => state.vault);
  const folds = useMemo(
    () => (vault && path ? readFolds(vault.path, path) : []),
    [vault, path],
  );
  const catalog = usePropertyCatalog((state) => state.catalog);
  const imageUrls = useImages((state) => state.urls);
  const bookmarks = useBookmarks((state) => state.items);
  const display = usePropertiesDisplay((state) => state.display);
  const filePicker = useRef<HTMLInputElement>(null);
  const cursor = useRef(0);
  const [extracting, setExtracting] = useState<Selection | null>(null);
  const [exporting, setExporting] = useState(false);
  const [presenting, setPresenting] = useState(false);
  const [merging, setMerging] = useState(false);
  const pendingReveal = useReveal((state) => state.pending);
  const [pickingTemplate, setPickingTemplate] = useState(false);
  const [menu, setMenu] = useState<EditorMenuRequest | null>(null);
  const [mode, setMode] = useState<Mode>("edit");
  const [head, setHead] = useState<Head | null>(null);
  const [tags, setTags] = useState<string[]>([]);

  useEffect(() => {
    void reportingErrors(() => usePropertyCatalog.getState().load());
  }, [path]);

  useEffect(() => {
    if (
      pendingReveal === null ||
      pendingReveal.path !== path ||
      !isActivePane(pane)
    ) {
      return;
    }
    const { settle, reveal } = useReveal.getState();
    settle();
    const found = subpathLine(bodyOf(draft), pendingReveal.subpath);
    if (found) {
      reveal(found.line, found.heading);
    }
  }, [pendingReveal, path, draft, pane]);

  useEffect(() => {
    void reportingErrors(async () =>
      setTags((await notesGateway.listTags()).map((tag) => tag.name)),
    );
  }, [entries]);

  useEffect(
    () =>
      useEditorCommands.subscribe(({ pending, handled }) => {
        if (pending === null || !isActivePane(pane)) {
          return;
        }
        setMode("edit");
        if (pending === "template") {
          handled();
          setPickingTemplate(true);
        } else if (pending === "attachment") {
          handled();
          filePicker.current?.click();
        } else if (pending === "slides") {
          handled();
          setPresenting(true);
        } else if (pending === "exportPdf") {
          handled();
          setExporting(true);
        } else if (pending === "record") {
          handled();
          void reportingErrors(() => useRecorder.getState().toggle());
        }
      }),
    [pane],
  );

  useEffect(() => {
    let current = true;
    void reportingErrors(async () => {
      const read = await notesGateway.readProperties(draft);
      if (current) {
        setHead({ ...read, content: draft });
      }
    });
    return () => {
      current = false;
    };
  }, [draft]);

  if (path === null) {
    return null;
  }
  const notes = entries
    .filter((entry) => entry.kind === "note")
    .map((entry) => entry.path);
  const files = entries
    .filter((entry) => entry.kind !== "folder")
    .map((entry) => entry.path);
  const title = path.slice(path.lastIndexOf("/") + 1).replace(/\.md$/i, "");
  const conflictCopyOf = conflictOriginal(path);
  const conflictOf =
    conflictCopyOf !== null && notes.includes(conflictCopyOf)
      ? conflictCopyOf
      : null;
  const source = display === "source" && mode === "edit";
  const showsProperties =
    display === "visible" || (display === "source" && mode === "preview");
  const bodyStart = source ? 0 : (head?.bodyStart ?? 0);
  const body = draft.slice(bodyStart);

  const searchTag = (tag: string) => useSearch.getState().show(`#${tag}`);
  const editBody = (text: string) => {
    const current = useEditor.getState().draft;
    edit(current.slice(0, bodyStart) + text);
  };
  const attach = async (file: File): Promise<string | null> => {
    const name =
      /^image\.\w+$/i.test(file.name) || file.name === ""
        ? pastedImageName(file.type, new Date())
        : file.name;
    const saved = await reportingErrors(async () =>
      notesGateway.saveAttachment(
        path,
        name,
        new Uint8Array(await file.arrayBuffer()),
      ),
    );
    if (!saved) {
      return null;
    }
    await reportingErrors(() => useVault.getState().refresh());
    return saved.link;
  };

  const insertTemplate = (template: string) =>
    void reportingErrors(async () => {
      const current = useEditor.getState().draft;
      const now = new Date();
      const inserted = await notesGateway.insertTemplate({
        template,
        note: path,
        content: current,
        at: bodyStart + cursor.current,
        date: localDate(now),
        hour: now.getHours(),
        minute: now.getMinutes(),
      });
      const read = await notesGateway.readProperties(inserted.content);
      setHead({ ...read, content: inserted.content });
      edit(inserted.content);
      useReveal
        .getState()
        .place(inserted.cursor - (source ? 0 : read.bodyStart));
    });
  const extract = (selection: Selection, title: string) =>
    void reportingErrors(async () => {
      const created = await notesGateway.createNote(null, title, path);
      await notesGateway.saveNote(created, selection.text);
      const link = await notesGateway.writeLink(path, created);
      const current = useEditor.getState().draft.slice(bodyStart);
      editBody(
        current.slice(0, selection.from) + link + current.slice(selection.to),
      );
      await useVault.getState().refresh();
    });
  const changeType = (name: string, kind: PropertyTypeView) =>
    void reportingErrors(async () => {
      await notesGateway.setPropertyType(name, kind);
      await usePropertyCatalog.getState().load();
    });
  const changeProperties = (properties: PropertyView[]) => {
    void reportingErrors(async () => {
      const current = useEditor.getState().draft;
      edit(await notesGateway.writeProperties(current, properties));
      await usePropertyCatalog.getState().load();
    });
  };

  return (
    <section
      className={
        conflictOf === null
          ? styles.note
          : `${styles.note} ${styles.conflicted}`
      }
    >
      <header className={styles.header}>
        <h1>{title}</h1>
        <span className={styles.words}>
          {t("editor.words", countWords(body))}
        </span>
        <BookmarkToggle
          path={path}
          position={findFileBookmark(bookmarks, path)}
        />
        {mode === "edit" && (
          <button
            type="button"
            className={styles.attach}
            title={t("templates.insert")}
            aria-label={t("templates.insert")}
            onClick={() => setPickingTemplate(true)}
          >
            <Icon name="template" />
          </button>
        )}
        {mode === "edit" && (
          <button
            type="button"
            className={styles.attach}
            title={t("images.attach")}
            aria-label={t("images.attach")}
            onClick={() => filePicker.current?.click()}
          >
            <Icon name="image" />
          </button>
        )}
        {mode === "edit" && canRecord() && <RecordButton />}
        <input
          ref={filePicker}
          type="file"
          accept="image/*"
          multiple
          hidden
          data-testid="image-picker"
        />
        <div role="group" className={styles.modes}>
          {(["edit", "preview"] as const).map((option) => (
            <button
              key={option}
              type="button"
              aria-pressed={mode === option}
              onClick={() => setMode(option)}
            >
              {t(`editor.${option}`)}
            </button>
          ))}
        </div>
      </header>
      {conflictOf !== null && (
        <ConflictBanner
          original={conflictOf}
          onCompare={() => setMerging(true)}
        />
      )}
      {head === null ? (
        <div />
      ) : (
        <div className={styles.content}>
          {!showsProperties ? null : head.valid ? (
            <PropertiesPanel
              properties={head.properties}
              catalog={catalog}
              editable={mode === "edit"}
              onChange={changeProperties}
              onChangeType={changeType}
              onFollow={followLink}
            />
          ) : (
            <p role="alert" className={styles.invalidProperties}>
              {t("properties.invalid")}
            </p>
          )}
          {mode === "edit" ? (
            <MarkdownEditor
              key={path}
              value={body}
              notes={notes}
              files={files}
              tags={tags}
              imageUrls={imageUrls}
              filePicker={filePicker}
              onChange={editBody}
              onFollow={followLink}
              onTag={searchTag}
              onImageTargets={(targets) =>
                void reportingErrors(() =>
                  useImages.getState().resolve(targets),
                )
              }
              onAttach={attach}
              onExtract={setExtracting}
              onCursor={(at) => {
                cursor.current = at;
              }}
              onMenu={setMenu}
              folds={folds}
              onFolds={(lines) => vault && writeFolds(vault.path, path, lines)}
            />
          ) : (
            <Preview
              path={path}
              source={body}
              onFollow={followLink}
              onTag={searchTag}
              onToggleTask={(line) => {
                const lines = body.split("\n");
                lines[line] = flipTask(lines[line] ?? "");
                editBody(lines.join("\n"));
              }}
            />
          )}
        </div>
      )}
      <EditorMenu
        request={menu}
        onInsertImage={() => filePicker.current?.click()}
        onInsertTemplate={() => setPickingTemplate(true)}
        onDismiss={() => setMenu(null)}
      />
      {pickingTemplate && (
        <TemplatePicker
          onPick={(template) => {
            setPickingTemplate(false);
            insertTemplate(template);
          }}
          onClose={() => setPickingTemplate(false)}
        />
      )}
      {extracting && (
        <PromptDialog
          title={t("composer.extract")}
          submitLabel={t("common.create")}
          onSubmit={(title) => {
            setExtracting(null);
            extract(extracting, title);
          }}
          onCancel={() => setExtracting(null)}
        />
      )}
      {merging && conflictOf !== null && (
        <ConflictMergeDialog
          original={conflictOf}
          copy={path}
          copyContent={draft}
          onClose={() => setMerging(false)}
        />
      )}
      {presenting && (
        <SlidesView
          path={path}
          source={draft.slice(head?.bodyStart ?? 0)}
          onClose={() => setPresenting(false)}
        />
      )}
      {exporting && (
        <ExportPdfDialog
          path={path}
          source={draft.slice(head?.bodyStart ?? 0)}
          onClose={() => setExporting(false)}
        />
      )}
      <HoverPreview />
    </section>
  );
}

function RecordButton() {
  const { t } = useTranslation();
  const recording = useRecorder((state) => state.recording);
  const label = recording ? t("recorder.stop") : t("recorder.start");
  return (
    <button
      type="button"
      className={`${styles.attach} ${recording ? styles.recording : ""}`}
      title={label}
      aria-label={label}
      aria-pressed={recording}
      onClick={() =>
        void reportingErrors(() => useRecorder.getState().toggle())
      }
    >
      <Icon name={recording ? "stop" : "microphone"} />
    </button>
  );
}

function ConflictBanner({
  original,
  onCompare,
}: {
  original: string;
  onCompare: () => void;
}) {
  const { t } = useTranslation();
  const name = original
    .slice(original.lastIndexOf("/") + 1)
    .replace(/\.md$/i, "");
  return (
    <div role="status" className={conflictStyles.banner}>
      {t("conflicts.banner", { original: name })}
      <button type="button" onClick={onCompare}>
        {t("conflicts.compare")}
      </button>
    </div>
  );
}

function BookmarkToggle({
  path,
  position,
}: {
  path: string;
  position: number[] | null;
}) {
  const { t } = useTranslation();
  const label = position ? t("bookmarks.removeThis") : t("bookmarks.add");
  return (
    <button
      type="button"
      className={styles.attach}
      title={label}
      aria-label={label}
      aria-pressed={position !== null}
      onClick={() =>
        void reportingErrors(() =>
          position
            ? useBookmarks.getState().remove(position)
            : useBookmarks
                .getState()
                .add({ kind: "file", target: path, subpath: null }),
        )
      }
    >
      <Icon name="bookmark" filled={position !== null} />
    </button>
  );
}

function isActivePane(pane: number | null): boolean {
  return pane === null || useVault.getState().activePane === pane;
}
