import { describe, expect, it } from "vitest";
import { renderMarkdown } from "./renderMarkdown";

describe("renderMarkdown", () => {
  it("renders wikilinks as links to their target", () => {
    // Arrange
    const source = "See [[Plan#Goals|the plan]] and [[Ideas]].";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toContain(
      '<a class="wikilink" href="#" data-target="Plan" data-subpath="Goals">the plan</a>',
    );
    expect(html).toContain(
      '<a class="wikilink" href="#" data-target="Ideas">Ideas</a>',
    );
  });

  it("renders Markdown links to vault files as links to their target", () => {
    // Arrange
    const source =
      "[the plan](<../My Plan.md#Goals>) [web](https://example.com) [up](#top)";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toContain(
      '<a href="../My%20Plan.md#Goals" class="wikilink" data-target="../My Plan.md" data-subpath="Goals">the plan</a>',
    );
    expect(html).toContain('<a href="https://example.com">web</a>');
    expect(html).toContain('<a href="#top">up</a>');
  });

  it("leaves a placeholder for embedded bases and base code blocks", () => {
    // Arrange
    const source = "![[Books.base#Read]]\n\n```base\nviews: []\n```\n";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toContain(
      '<span class="embedded-base" data-base-file="Books.base" data-base-view="Read"></span>',
    );
    expect(html).toContain(
      '<div class="embedded-base" data-base-code="views: []\n"></div>',
    );
  });

  it("leaves wikilinks inside code untouched", () => {
    // Arrange
    const source = "`[[Plan]]`";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toBe("<p><code>[[Plan]]</code></p>\n");
  });

  it("escapes raw HTML", () => {
    // Arrange
    const source = "<script>alert(1)</script>";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).not.toContain("<script>");
  });

  it("renders ordinary Markdown", () => {
    // Arrange
    const source = "# Title\n\n- **bold** item";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toContain("<h1>Title</h1>");
    expect(html).toContain("<strong>bold</strong>");
  });

  it("renders callouts with their kind, icon and title", () => {
    // Arrange
    const source = "> [!warning] Mind the gap\n> Body **text**";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toContain('<div class="callout" data-callout="warning">');
    expect(html).toContain("Mind the gap</span></div>");
    expect(html).toContain("<p>Body <strong>text</strong></p>");
    expect(html).not.toContain("[!warning]");
  });

  it("renders foldable callouts, aliases and callouts without a body", () => {
    // Arrange
    const sources = [
      "> [!faq]- Why?\n> Because.",
      "> [!tip]+\n> Open by default",
      "> [!unknown] Only a title",
    ];

    // Act
    const [folded, open, bare] = sources.map((source) =>
      renderMarkdown(source),
    );

    // Assert
    expect(folded).toContain(
      '<details class="callout" data-callout="question">',
    );
    expect(folded).not.toContain(" open>");
    expect(open).toContain('data-callout="tip" open>');
    expect(open).toContain("Tip</span>");
    expect(bare).toContain('data-callout="note"');
    expect(bare).toContain("Only a title");
    expect(bare).not.toContain("<p>");
  });

  it("keeps plain quotes as quotes", () => {
    // Arrange
    const source = "> Just a quote";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toBe("<blockquote>\n<p>Just a quote</p>\n</blockquote>\n");
  });

  it("renders task lists with checkboxes that know their source line", () => {
    // Arrange
    const source = "- [ ] Write\n- [x] Publish\n- Plain";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toContain(
      '<li class="task-item"><input class="task" type="checkbox" data-line="0"> Write</li>',
    );
    expect(html).toContain(
      '<li class="task-item done"><input class="task" type="checkbox" data-line="1" checked> Publish</li>',
    );
    expect(html).toContain("<li>Plain</li>");
  });

  it("renders highlights and hides comments", () => {
    // Arrange
    const source =
      "A ==marked **word**== and %%hidden%% text\n\n%%\nblock\ncomment\n%%\n\nAfter == not == marked";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toContain("<mark>marked <strong>word</strong></mark>");
    expect(html).toContain(
      "A <mark>marked <strong>word</strong></mark> and text",
    );
    expect(html).not.toContain("hidden");
    expect(html).not.toContain("block");
    expect(html).toContain("After == not == marked");
  });

  it("renders tags but not headings, numbers or anchors", () => {
    // Arrange
    const source =
      "#idea and #saga/norte/ in text, issue #12, [[Note#Part]], `#code`";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toContain('<span class="tag" data-tag="idea">#idea</span>');
    expect(html).toContain(
      '<span class="tag" data-tag="saga/norte">#saga/norte</span>',
    );
    expect(html).toContain("issue #12");
    expect(html).toContain("<code>#code</code>");
    expect(html.match(/class="tag"/g)).toHaveLength(2);
  });

  it("wraps tables and labels code blocks with their language", () => {
    // Arrange
    const source =
      "| a | b |\n|---|---|\n| 1 | 2 |\n\n```rust\nfn main() {}\n```\n\n```\nplain\n```";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toContain('<div class="table"><table>');
    expect(html).toContain(
      '<div class="code-block"><span class="code-language">rust</span><pre>',
    );
    expect(html).toContain("<pre><code>plain");
  });

  it("leaves a placeholder with a card for embedded notes", () => {
    // Arrange
    const source = "![[Capítulo 1#^cita]] and [[Plan]] and ![[Mapa.canvas]]";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toContain(
      '<span class="embedded-note" data-embed-target="Capítulo 1" data-embed-subpath="^cita"><a class="wikilink embed" href="#" data-target="Capítulo 1" data-subpath="^cita">',
    );
    expect(html).toContain(
      '<a class="wikilink embed" href="#" data-target="Mapa.canvas">Mapa.canvas</a>',
    );
    expect(html).toContain('<a class="wikilink" href="#" data-target="Plan">');
    expect(html).not.toContain("!<a");
  });

  it("shows image embeds and Markdown images from their resolved files", () => {
    // Arrange
    const source =
      "![[Portada.webp|300]] ![[Mapa.png|200x100]] ![alt text](Recursos/Mi%20mapa.png) ![web](https://example.com/a.png)";
    const images = {
      "Portada.webp": "asset://Recursos/Portada.webp",
      "Mapa.png": "asset://Mapa.png",
      "Recursos/Mi mapa.png": "asset://Recursos/Mi%20mapa.png",
    };

    // Act
    const html = renderMarkdown(source, images);

    // Assert
    expect(html).toContain(
      '<img class="embed-image" src="asset://Recursos/Portada.webp" alt="" data-image="Portada.webp" width="300" loading="lazy">',
    );
    expect(html).toContain('data-image="Mapa.png" width="200" height="100"');
    expect(html).toContain('alt="alt text" data-image="Recursos/Mi mapa.png"');
    expect(html).toContain('src="https://example.com/a.png" alt="web"');
  });

  it("shows the name of images that cannot be found", () => {
    // Arrange
    const source = "![[Missing.png]] ![x](nope.jpg)";

    // Act
    const html = renderMarkdown(source, {});

    // Assert
    expect(html).toContain(
      '<span class="embed-image missing" data-image="Missing.png">Missing.png</span>',
    );
    expect(html).toContain('data-image="nope.jpg">nope.jpg</span>');
  });

  it("plays audio and video embeds and shows PDFs at the requested page", () => {
    // Arrange
    const source =
      "![[voz.m4a]]\n\n![[clip.mp4]]\n\n![[guion.pdf#page=3]]\n\n![[falta.mp3]]";
    const files = {
      "voz.m4a": "asset://voz.m4a",
      "clip.mp4": "asset://clip.mp4",
      "guion.pdf": "asset://guion.pdf",
    };

    // Act
    const html = renderMarkdown(source, files);

    // Assert
    expect(html).toContain(
      '<audio class="embed-audio" controls src="asset://voz.m4a" data-media="voz.m4a"></audio>',
    );
    expect(html).toContain(
      '<video class="embed-video" controls src="asset://clip.mp4" data-media="clip.mp4"></video>',
    );
    expect(html).toContain(
      '<iframe class="embed-pdf" src="asset://guion.pdf#page=3" title="guion.pdf" data-media="guion.pdf"></iframe>',
    );
    expect(html).toContain(
      '<span class="embed-image missing" data-media="falta.mp3">falta.mp3</span>',
    );
  });

  it("renders inline and block math with KaTeX", () => {
    // Arrange
    const source = "Area $\\pi r^2$ costs $5 and $6.\n\n$$\n\\frac{a}{b}\n$$";

    // Act
    const html = renderMarkdown(source);

    // Assert
    const page = document.createElement("div");
    page.innerHTML = html;
    expect(page.querySelectorAll(".katex")).toHaveLength(2);
    expect(page.querySelector(".math-block .katex-display")).not.toBeNull();
    expect(page.textContent).toContain("costs $5 and $6.");
  });

  it("keeps math source free of other Markdown rules", () => {
    // Arrange
    const source = "$a_b_c #tag$";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).not.toContain("<em>");
    expect(html).not.toContain("data-tag");
  });

  it("renders footnotes", () => {
    // Arrange
    const source = "Claim[^1] and inline^[Aside].\n\n[^1]: Source.";

    // Act
    const html = renderMarkdown(source);

    // Assert
    const page = document.createElement("div");
    page.innerHTML = html;
    expect(page.querySelectorAll("sup.footnote-ref")).toHaveLength(2);
    expect(page.querySelector(".footnotes")?.textContent).toContain("Source.");
    expect(page.querySelector(".footnotes")?.textContent).toContain("Aside");
  });

  it("leaves a placeholder for Mermaid diagrams", () => {
    // Arrange
    const source = "```mermaid\ngraph TD\n  A --> B\n```";

    // Act
    const html = renderMarkdown(source);

    // Assert
    expect(html).toBe(
      '<div class="mermaid-diagram" data-mermaid="graph TD\n  A --&gt; B\n"></div>',
    );
  });
});
