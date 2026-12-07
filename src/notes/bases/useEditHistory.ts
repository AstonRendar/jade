import { useMemo } from "react";
import type { PropertyValueView } from "../../shared/bindings/PropertyValueView";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";

export type PropertyEdit = {
  path: string;
  key: string;
  before: PropertyValueView;
  after: PropertyValueView;
};

const write = (path: string, key: string, value: PropertyValueView) =>
  void reportingErrors(() => notesGateway.setNoteProperty(path, key, value));

export function useEditHistory() {
  return useMemo(() => {
    const done: PropertyEdit[] = [];
    const undone: PropertyEdit[] = [];
    return {
      apply(edit: PropertyEdit) {
        done.push(edit);
        undone.length = 0;
        write(edit.path, edit.key, edit.after);
      },
      undo() {
        const edit = done.pop();
        if (edit) {
          undone.push(edit);
          write(edit.path, edit.key, edit.before);
        }
      },
      redo() {
        const edit = undone.pop();
        if (edit) {
          done.push(edit);
          write(edit.path, edit.key, edit.after);
        }
      },
    };
  }, []);
}
