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

function createLightbox() {
  let dialog = document.querySelector("dialog.mermaid-modal");
  if (dialog) return dialog;

  dialog = document.createElement("dialog");
  dialog.className = "mermaid-modal";
  dialog.setAttribute("aria-label", "Vista ampliada del diagrama");
  dialog.innerHTML = `
    <div class="mermaid-modal-bar">
      <span class="mermaid-modal-title">Diagrama</span>
      <div class="mermaid-modal-controls">
        <button type="button" data-zoom="out" aria-label="Alejar">−</button>
        <span class="mermaid-zoom-pct" aria-live="polite">100%</span>
        <button type="button" data-zoom="in" aria-label="Acercar">+</button>
        <button type="button" data-zoom="reset" aria-label="Restablecer zoom">Restablecer</button>
        <button type="button" data-zoom="close" aria-label="Cerrar">✕</button>
      </div>
    </div>
    <div class="mermaid-modal-stage">
      <div class="mermaid-modal-canvas"></div>
    </div>
  `;
  document.body.appendChild(dialog);

  const stage = dialog.querySelector(".mermaid-modal-stage");
  const canvas = dialog.querySelector(".mermaid-modal-canvas");
  const pct = dialog.querySelector(".mermaid-zoom-pct");

  let scale = 1;
  let tx = 0;
  let ty = 0;
  let dragging = false;
  let startX = 0;
  let startY = 0;

  function applyTransform() {
    canvas.style.transform = `translate(${tx}px, ${ty}px) scale(${scale})`;
    pct.textContent = `${Math.round(scale * 100)}%`;
  }

  function setScale(next) {
    scale = Math.min(4, Math.max(0.5, Math.round(next * 100) / 100));
    applyTransform();
  }

  function resetView() {
    scale = 1;
    tx = 0;
    ty = 0;
    applyTransform();
  }

  dialog.openDiagram = (svgEl) => {
    canvas.innerHTML = "";
    const clone = svgEl.cloneNode(true);
    clone.removeAttribute("style");
    clone.style.maxWidth = "none";
    canvas.appendChild(clone);
    resetView();
    dialog.showModal();
  };

  dialog
    .querySelector('[data-zoom="in"]')
    .addEventListener("click", () => setScale(scale + 0.25));
  dialog
    .querySelector('[data-zoom="out"]')
    .addEventListener("click", () => setScale(scale - 0.25));
  dialog
    .querySelector('[data-zoom="reset"]')
    .addEventListener("click", resetView);
  dialog
    .querySelector('[data-zoom="close"]')
    .addEventListener("click", () => dialog.close());

  dialog.addEventListener("click", (e) => {
    if (e.target === dialog) dialog.close();
  });

  stage.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      const delta = e.deltaY < 0 ? 0.15 : -0.15;
      setScale(scale + delta);
    },
    { passive: false },
  );

  stage.addEventListener("pointerdown", (e) => {
    dragging = true;
    startX = e.clientX - tx;
    startY = e.clientY - ty;
    stage.setPointerCapture(e.pointerId);
    stage.classList.add("is-dragging");
  });

  stage.addEventListener("pointermove", (e) => {
    if (!dragging) return;
    tx = e.clientX - startX;
    ty = e.clientY - startY;
    applyTransform();
  });

  const endDrag = () => {
    dragging = false;
    stage.classList.remove("is-dragging");
  };
  stage.addEventListener("pointerup", endDrag);
  stage.addEventListener("pointercancel", endDrag);

  return dialog;
}

function attachExpandControls(target, dialog) {
  const frame = target.closest(".mermaid-frame");
  if (!frame || frame.dataset.expandBound === "true") return;
  frame.dataset.expandBound = "true";

  const open = () => {
    const svg = target.querySelector("svg");
    if (svg) dialog.openDiagram(svg);
  };

  const btn = frame.querySelector(".mermaid-expand-btn");
  btn?.addEventListener("click", open);
  target.addEventListener("click", open);
  target.addEventListener("keydown", (e) => {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      open();
    }
  });
}

async function initMermaid() {
  const blocks = collectMermaidBlocks();
  const existing = Array.from(
    document.querySelectorAll(".mermaid[data-mermaid-src]"),
  );
  if (!blocks.length && !existing.length) return;

  const { default: mermaid } = await import(MERMAID_CDN);
  const dialog = createLightbox();

  const targets = blocks.map(({ container, source }) => {
    const frame = document.createElement("div");
    frame.className = "mermaid-frame";

    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "mermaid-expand-btn";
    btn.setAttribute("aria-label", "Ampliar diagrama");
    btn.textContent = "Ampliar ⤢";

    const wrapper = document.createElement("div");
    wrapper.className = "mermaid";
    wrapper.tabIndex = 0;
    wrapper.setAttribute("role", "button");
    wrapper.setAttribute("aria-label", "Haz clic para ampliar el diagrama");
    wrapper.dataset.mermaidSrc = source;
    wrapper.textContent = source;

    frame.append(btn, wrapper);
    container.replaceWith(frame);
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
    for (const el of allTargets) {
      attachExpandControls(el, dialog);
    }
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
