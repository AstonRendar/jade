import { create } from "zustand";
import { useAttachmentQueue } from "../store/attachmentQueueStore";
import { recordingName } from "./recording";

type RecorderState = {
  recording: boolean;
  toggle: () => Promise<void>;
};

let recorder: MediaRecorder | null = null;

export const useRecorder = create<RecorderState>((set) => ({
  recording: false,
  toggle: async () => {
    if (recorder) {
      recorder.stop();
      recorder = null;
      set({ recording: false });
      return;
    }
    const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
    const started = new MediaRecorder(stream);
    const chunks: Blob[] = [];
    started.ondataavailable = (event) => chunks.push(event.data);
    started.onstop = () => {
      stream.getTracks().forEach((track) => track.stop());
      const type = started.mimeType;
      useAttachmentQueue.getState().add([
        new File(chunks, recordingName(type, new Date()), {
          type: type.split(";")[0],
        }),
      ]);
    };
    started.start();
    recorder = started;
    set({ recording: true });
  },
}));
