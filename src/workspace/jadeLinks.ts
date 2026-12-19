/** What a `jade://` link asks for, like Obsidian's `obsidian://` URIs. */
export type JadeLink =
  | { action: "open"; vault: VaultRef; file: string | null }
  | { action: "search"; vault: VaultRef; query: string };

/** A vault by its folder name or by its absolute path. */
export type VaultRef = { name: string } | { path: string } | null;

export function parseJadeLink(url: string): JadeLink | null {
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    return null;
  }
  if (parsed.protocol !== "jade:") {
    return null;
  }
  const action = parsed.hostname || parsed.pathname.replace(/^\/+/, "");
  const params = parsed.searchParams;
  const vault = vaultOf(params);
  if (action === "open") {
    return { action, vault, file: params.get("file") };
  }
  if (action === "search") {
    return { action, vault, query: params.get("query") ?? "" };
  }
  return null;
}

/** The vault a link names among the known ones: the open vault first, then the recent ones. */
export function findVault(
  vault: VaultRef,
  open: string | null,
  recent: string[],
): string | null {
  if (vault === null) {
    return open;
  }
  if ("path" in vault) {
    return vault.path;
  }
  const known = [...(open === null ? [] : [open]), ...recent];
  return known.find((path) => folderName(path) === vault.name) ?? null;
}

function vaultOf(params: URLSearchParams): VaultRef {
  const path = params.get("path");
  if (path !== null && path !== "") {
    return { path };
  }
  const name = params.get("vault");
  return name !== null && name !== "" ? { name } : null;
}

function folderName(path: string): string {
  return (
    path
      .replace(/[\\/]+$/, "")
      .split(/[\\/]/)
      .pop() ?? path
  );
}
