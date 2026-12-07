import { useState } from "react";
import { useTranslation } from "react-i18next";
import { ContextMenu, type MenuItem } from "../../shared/ui/ContextMenu";
import { ConfirmDialog, PromptDialog } from "../../shared/ui/Dialog";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";
import { useSearch } from "../store/searchStore";
import { useTreeReveal } from "../store/treeRevealStore";
import { useVault } from "../store/vaultStore";
import { parentOf } from "../ui/buildTree";
import type { EditorMenuRequest } from "./MarkdownEditor";

type FileDialog = { kind: "rename" | "delete"; path: string } | null;

type EditorMenuProps = {
  request: EditorMenuRequest | null;
  onInsertImage: () => void;
  onInsertTemplate: () => void;
  onDismiss: () => void;
};

export function EditorMenu({
  request,
  onInsertImage,
  onInsertTemplate,
  onDismiss,
}: EditorMenuProps) {
  const { t } = useTranslation();
  const [dialog, setDialog] = useState<FileDialog>(null);
  const withImage = (action: (path: string) => void) => () => {
    const target = request?.image;
    if (target) {
      void reportingErrors(async () => {
        const [resolved] = await notesGateway.resolveFiles([target]);
        if (resolved?.path) {
          action(resolved.path);
        }
      });
    }
  };
  const close = () => setDialog(null);
  const name = dialog
    ? dialog.path.slice(dialog.path.lastIndexOf("/") + 1)
    : "";

  return (
    <>
      {request && (
        <ContextMenu
          x={request.x}
          y={request.y}
          onClose={onDismiss}
          items={menuItems(request, t, {
            open: withImage((path) => useVault.getState().select(path)),
            reveal: withImage((path) => {
              useSearch.getState().close();
              useTreeReveal.getState().reveal(path);
            }),
            rename: withImage((path) => setDialog({ kind: "rename", path })),
            remove: withImage((path) => setDialog({ kind: "delete", path })),
            onInsertImage,
            onInsertTemplate,
          })}
        />
      )}
      {dialog?.kind === "rename" && (
        <PromptDialog
          title={t("tree.rename")}
          initialValue={name}
          submitLabel={t("tree.rename")}
          onSubmit={(next) => {
            close();
            const folder = parentOf(dialog.path);
            void reportingErrors(() =>
              useVault
                .getState()
                .rename(dialog.path, folder ? `${folder}/${next}` : next),
            );
          }}
          onCancel={close}
        />
      )}
      {dialog?.kind === "delete" && (
        <ConfirmDialog
          title={t("tree.delete")}
          message={t("tree.deleteConfirm", { name })}
          confirmLabel={t("tree.delete")}
          onConfirm={() => {
            close();
            void reportingErrors(() => useVault.getState().remove(dialog.path));
          }}
          onCancel={close}
        />
      )}
    </>
  );
}

function menuItems(
  request: EditorMenuRequest,
  t: (key: string) => string,
  actions: {
    open: () => void;
    reveal: () => void;
    rename: () => void;
    remove: () => void;
    onInsertImage: () => void;
    onInsertTemplate: () => void;
  },
): MenuItem[] {
  const items: MenuItem[] = [];
  if (request.image) {
    const link = `![[${request.image}]]`;
    items.push(
      { label: t("images.open"), action: actions.open },
      { label: t("images.reveal"), action: actions.reveal },
      {
        label: t("images.copyLink"),
        action: () => void navigator.clipboard.writeText(link),
      },
      { label: t("images.rename"), action: actions.rename },
      { label: t("images.delete"), action: actions.remove },
    );
  }
  if (request.selection) {
    items.push(
      {
        label: t("editor.cut"),
        action: () =>
          void reportingErrors(async () => {
            await navigator.clipboard.writeText(request.selection);
            request.replaceSelection("");
          }),
      },
      {
        label: t("editor.copy"),
        action: () => void navigator.clipboard.writeText(request.selection),
      },
    );
  }
  items.push(
    {
      label: t("editor.paste"),
      action: () => void reportingErrors(() => paste(request)),
    },
    { label: t("images.attach"), action: actions.onInsertImage },
    { label: t("templates.insert"), action: actions.onInsertTemplate },
  );
  return items;
}

async function paste(request: EditorMenuRequest) {
  const files: File[] = [];
  for (const item of await navigator.clipboard.read()) {
    const type = item.types.find((kind) => kind.startsWith("image/"));
    if (type) {
      files.push(new File([await item.getType(type)], "", { type }));
    }
  }
  if (files.length > 0) {
    request.insertFiles(files);
  } else {
    request.replaceSelection(await navigator.clipboard.readText());
  }
}
