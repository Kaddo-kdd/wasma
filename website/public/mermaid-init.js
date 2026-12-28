const MERMAID_CDN =
  "https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs";

function collectMermaidBlocks() {
  const nodes = [];
  // Starlight / Expressive Code blocks
  document.querySelectorAll('pre[data-language="mermaid"]').forEach((pre) => {
    const container = pre.closest(".expressive-code") || pre;
    const lines = Array.from(pre.querySelectorAll(".ec-line")).map(
      (el) => el.textContent ?? "",
    );
    const source = (
      lines.length ? lines.join("\n") : (pre.textContent ?? "")
    ).trim();
    if (source) nodes.push({ container, source });
  });

  // Standard Astro / Shiki markdown blocks
  document.querySelectorAll("pre > code.language-mermaid").forEach((code) => {
    const pre = code.parentElement;
    if (!pre || pre.dataset.language === "mermaid") return;
    const source = (code.textContent ?? "").trim();
    if (source) nodes.push({ container: pre, source });
  });

  return nodes;
}

async function initMermaid() {
  const blocks = collectMermaidBlocks();
  const existing = Array.from(
    document.querySelectorAll(".mermaid[data-mermaid-src]"),
  );
  if (!blocks.length && !existing.length) return;

  const { default: mermaid } = await import(MERMAID_CDN);

  const targets = blocks.map(({ container, source }) => {
    const wrapper = document.createElement("div");
    wrapper.className = "mermaid";
    wrapper.dataset.mermaidSrc = source;
    wrapper.textContent = source;
    container.replaceWith(wrapper);
    return wrapper;
  });

  const allTargets = [...existing, ...targets];

  async function renderAll() {
    const isLight = document.documentElement.dataset.theme === "light";
    mermaid.initialize({
      startOnLoad: false,
      securityLevel: "strict",
      theme: isLight ? "default" : "dark",
    });
    for (const el of allTargets) {
      el.removeAttribute("data-processed");
      el.textContent = el.dataset.mermaidSrc ?? "";
    }
    await mermaid.run({ nodes: allTargets });
  }

  await renderAll();

  const observer = new MutationObserver((mutations) => {
    if (mutations.some((m) => m.attributeName === "data-theme")) {
      void renderAll();
    }
  });
  observer.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["data-theme"],
  });
}

if (document.readyState === "loading") {
  document.addEventListener("DOMContentLoaded", () => void initMermaid());
} else {
  void initMermaid();
}
