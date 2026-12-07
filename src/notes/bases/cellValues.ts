import type { CellView } from "../../shared/bindings/CellView";
import type { PropertyValueView } from "../../shared/bindings/PropertyValueView";

export function textOf(cell: CellView): string {
  switch (cell.type) {
    case "null":
      return "";
    case "text":
    case "number":
    case "boolean":
      return String(cell.value);
    case "date":
      return new Date(cell.milliseconds).toISOString().slice(0, 10);
    case "link":
      return cell.label
        ? `[[${cell.target}|${cell.label}]]`
        : `[[${cell.target}]]`;
    case "file":
      return `[[${cell.path}]]`;
    case "list":
      return cell.items.map(textOf).join(", ");
  }
}

export function parse(text: string, previous: CellView): PropertyValueView {
  const trimmed = text.trim();
  if (trimmed === "") {
    return { type: "null" };
  }
  if (previous.type === "list") {
    return {
      type: "list",
      items: trimmed
        .split(",")
        .map((item) => item.trim())
        .filter((item) => item !== "")
        .map((item) => ({ type: "text", value: item })),
    };
  }
  if (previous.type === "boolean" && /^(true|false)$/i.test(trimmed)) {
    return { type: "boolean", value: trimmed.toLowerCase() === "true" };
  }
  const number = Number(trimmed);
  if (previous.type === "number" && !Number.isNaN(number)) {
    return { type: "number", value: number };
  }
  return { type: "text", value: trimmed };
}

export function valueOf(cell: CellView): PropertyValueView {
  switch (cell.type) {
    case "null":
      return { type: "null" };
    case "text":
    case "number":
    case "boolean":
      return cell;
    case "date":
      return { type: "text", value: textOf(cell) };
    case "link":
      return { type: "text", value: `[[${cell.target}]]` };
    case "file":
      return { type: "text", value: `[[${cell.path}]]` };
    case "list":
      return { type: "list", items: cell.items.map(valueOf) };
  }
}
