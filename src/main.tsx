import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { createI18n, resolveLocale } from "./shared/i18n";
import "./shared/ui/global.css";
import { popoutOf } from "./workspace/popout";
import { PopoutWorkspace } from "./workspace/PopoutWorkspace";
import { Workspace } from "./workspace/Workspace";

const container = document.getElementById("root");
if (!container) {
  throw new Error("Root element not found");
}

const popout = popoutOf(window.location.search);

createI18n(resolveLocale(navigator.languages)).then((i18n) => {
  createRoot(container).render(
    <StrictMode>
      {popout ? (
        <PopoutWorkspace i18n={i18n} popout={popout} />
      ) : (
        <Workspace i18n={i18n} />
      )}
    </StrictMode>,
  );
});
