import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { resetStores } from "../../shared/testing/resetStores";
import {
  AUTOSAVE_DELAY_MS,
  editorFor,
  flushEditors,
  reloadEditors,
  setActiveEditor,
  useEditor,
} from "./editorStore";

type Call = { command: string; args: Record<string, unknown> };

describe("editor store", () => {
  let calls: Call[];
  let disk: Record<string, string>;

  beforeEach(() => {
    resetStores();
    calls = [];
    disk = { "ideas.md": "first", "plan.md": "plan" };
    mockIPC((command, args) => {
      const values = (args ?? {}) as Record<string, unknown>;
      calls.push({ command, args: values });
      if (command === "notes_read_note") {
        return disk[values.path as string];
      }
      if (command === "notes_save_note") {
        disk[values.path as string] = values.content as string;
      }
      return null;
    });
  });

  afterEach(() => {
    vi.useRealTimers();
    clearMocks();
  });

  it("loads the note from disk", async () => {
    // Arrange
    const editor = useEditor.getState();

    // Act
    await editor.load("ideas.md");

    // Assert
    expect(useEditor.getState()).toMatchObject({
      path: "ideas.md",
      draft: "first",
    });
  });

  it("saves automatically shortly after the last edit", async () => {
    // Arrange
    vi.useFakeTimers();
    await useEditor.getState().load("ideas.md");

    // Act
    useEditor.getState().edit("second");
    useEditor.getState().edit("third");
    await vi.advanceTimersByTimeAsync(AUTOSAVE_DELAY_MS);

    // Assert
    expect(saves()).toEqual([{ path: "ideas.md", content: "third" }]);
  });

  it("flushes pending edits immediately", async () => {
    // Arrange
    await useEditor.getState().load("ideas.md");
    useEditor.getState().edit("second");

    // Act
    await useEditor.getState().flush();

    // Assert
    expect(saves()).toEqual([{ path: "ideas.md", content: "second" }]);
    expect(useEditor.getState().isDirty()).toBe(false);
  });

  it("saves the previous note before opening another", async () => {
    // Arrange
    await useEditor.getState().load("ideas.md");
    useEditor.getState().edit("second");

    // Act
    await useEditor.getState().load("plan.md");

    // Assert
    expect(saves()).toEqual([{ path: "ideas.md", content: "second" }]);
    expect(useEditor.getState().draft).toBe("plan");
  });

  it("reloads the open note when it changes on disk and has no edits", async () => {
    // Arrange
    await useEditor.getState().load("ideas.md");
    disk["ideas.md"] = "from another device";

    // Act
    await useEditor.getState().reloadIfChanged(["ideas.md"]);

    // Assert
    expect(useEditor.getState().draft).toBe("from another device");
  });

  it("keeps unsaved edits when the note changes on disk", async () => {
    // Arrange
    await useEditor.getState().load("ideas.md");
    useEditor.getState().edit("mine");
    disk["ideas.md"] = "theirs";

    // Act
    await useEditor.getState().reloadIfChanged(["ideas.md"]);

    // Assert
    expect(useEditor.getState().draft).toBe("mine");
  });

  it("saves and acknowledges when the core asks to flush", async () => {
    // Arrange
    await useEditor.getState().load("ideas.md");
    useEditor.getState().edit("second");

    // Act
    await useEditor.getState().answerFlushRequest(7);

    // Assert
    expect(commands()).toEqual([
      "notes_read_note",
      "notes_save_note",
      "editor_flush_completed",
    ]);
    expect(calls.at(-1)?.args).toEqual({ id: 7 });
  });

  it("keeps one editor per pane and follows the active one", async () => {
    // Arrange
    await editorFor("1").getState().load("ideas.md");
    await editorFor("2").getState().load("plan.md");

    // Act
    setActiveEditor("2");
    const active = useEditor.getState().path;
    setActiveEditor("1");

    // Assert
    expect(active).toBe("plan.md");
    expect(useEditor.getState().path).toBe("ideas.md");
  });

  it("shares the draft of a note open in two panes and saves it once", async () => {
    // Arrange
    await editorFor("1").getState().load("ideas.md");
    editorFor("1").getState().edit("unsaved");
    await editorFor("2").getState().load("ideas.md");

    // Act
    editorFor("2").getState().edit("both");
    const shared = editorFor("1").getState().draft;
    await flushEditors();

    // Assert
    expect(shared).toBe("both");
    expect(saves()).toEqual([{ path: "ideas.md", content: "both" }]);
    expect(editorFor("1").getState().isDirty()).toBe(false);
    expect(editorFor("2").getState().isDirty()).toBe(false);
  });

  it("flushes and reloads every pane's note", async () => {
    // Arrange
    await editorFor("1").getState().load("ideas.md");
    await editorFor("2").getState().load("plan.md");
    editorFor("1").getState().edit("edited");
    disk["plan.md"] = "from another device";

    // Act
    await flushEditors();
    await reloadEditors(["plan.md"]);

    // Assert
    expect(saves()).toEqual([{ path: "ideas.md", content: "edited" }]);
    expect(editorFor("2").getState().draft).toBe("from another device");
  });

  function saves() {
    return calls
      .filter((call) => call.command === "notes_save_note")
      .map((call) => call.args);
  }

  function commands() {
    return calls.map((call) => call.command);
  }
});
