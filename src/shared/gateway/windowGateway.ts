import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import type { ErrorView } from "../bindings/ErrorView";

/** Desktop windows of the app; each one loads the frontend at the given address. */
export const windowGateway = {
  open: (label: string, url: string, title: string): Promise<void> =>
    new Promise((resolve, reject) => {
      const window = new WebviewWindow(label, {
        url,
        title,
        width: 900,
        height: 700,
        dragDropEnabled: false,
      });
      void window.once("tauri://created", () => resolve());
      void window.once("tauri://error", (event) => {
        const failure: ErrorView = {
          code: "unexpected",
          params: { detail: String(event.payload) },
        };
        reject(failure);
      });
    }),
};
