import type {
  CompletionContext,
  CompletionResult,
} from "@codemirror/autocomplete";
import type { SlashCommand } from "../store/slashCommandStore";
import { inCode } from "./tags";

const SLASH_BEFORE = /(?<=^|\s)\/[^\s/]*$/u;

export function completeSlash(
  context: CompletionContext,
  commands: SlashCommand[],
): CompletionResult | null {
  const match = context.matchBefore(SLASH_BEFORE);
  if (!match || inCode(context.state, match.from)) {
    return null;
  }
  return {
    from: match.from + 1,
    validFor: /^[^\s/]*$/u,
    options: commands.map((command) => ({
      label: command.label,
      type: "keyword",
      apply: (view, _completion, _from, to) => {
        view.dispatch({ changes: { from: match.from, to, insert: "" } });
        command.run();
      },
    })),
  };
}
