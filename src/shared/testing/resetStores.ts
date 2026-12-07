import { useBookmarks } from "../../notes/store/bookmarkStore";
import { useEditor } from "../../notes/store/editorStore";
import { useEditorCommands } from "../../notes/store/editorCommandStore";
import { useImages } from "../../notes/store/imageStore";
import { usePinnedCommands } from "../../notes/store/pinnedCommandStore";
import { useSlashCommands } from "../../notes/store/slashCommandStore";
import { useHoverPreview } from "../../notes/store/hoverPreviewStore";
import { usePropertiesDisplay } from "../../notes/store/propertiesDisplayStore";
import { usePropertyCatalog } from "../../notes/store/propertyStore";
import { useReveal } from "../../notes/store/revealStore";
import { useSearch } from "../../notes/store/searchStore";
import { useTreeReveal } from "../../notes/store/treeRevealStore";
import { useVault } from "../../notes/store/vaultStore";
import { usePreferences } from "../../preferences/store/preferencesStore";
import { useSync } from "../../sync/store/syncStore";
import { usePlatform } from "../../workspace/platformStore";
import { useNotifications } from "../ui/notificationStore";

export function resetStores() {
  useEditor.getState().reset();
  useVault.setState(useVault.getInitialState(), true);
  useBookmarks.setState(useBookmarks.getInitialState(), true);
  useReveal.setState(useReveal.getInitialState(), true);
  useTreeReveal.setState(useTreeReveal.getInitialState(), true);
  useSearch.setState(useSearch.getInitialState(), true);
  usePropertiesDisplay.setState(usePropertiesDisplay.getInitialState(), true);
  usePropertyCatalog.setState(usePropertyCatalog.getInitialState(), true);
  useImages.setState(useImages.getInitialState(), true);
  usePinnedCommands.setState(usePinnedCommands.getInitialState(), true);
  useEditorCommands.setState(useEditorCommands.getInitialState(), true);
  useSlashCommands.setState(useSlashCommands.getInitialState(), true);
  useHoverPreview.setState(useHoverPreview.getInitialState(), true);
  usePreferences.setState(usePreferences.getInitialState(), true);
  useNotifications.setState(useNotifications.getInitialState(), true);
  useSync.setState(useSync.getInitialState(), true);
  usePlatform.setState(usePlatform.getInitialState(), true);
}
