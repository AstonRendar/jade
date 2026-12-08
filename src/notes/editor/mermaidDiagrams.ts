let diagrams = 0;

export async function drawDiagrams(elements: HTMLElement[]): Promise<void> {
  if (elements.length === 0) {
    return;
  }
  const { default: mermaid } = await import("mermaid");
  mermaid.initialize({
    startOnLoad: false,
    securityLevel: "strict",
    theme: prefersDark() ? "dark" : "default",
  });
  for (const element of elements) {
    const source = element.dataset.mermaid ?? "";
    diagrams += 1;
    try {
      const { svg } = await mermaid.render(`mermaid-${diagrams}`, source);
      element.innerHTML = svg;
    } catch {
      const code = document.createElement("pre");
      code.textContent = source;
      element.replaceChildren(code);
      element.classList.add("invalid");
    }
  }
}

function prefersDark(): boolean {
  return getComputedStyle(document.documentElement).colorScheme === "dark";
}
