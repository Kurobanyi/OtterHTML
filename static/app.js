(() => {
  "use strict";

  const state = {
    modules: [],
    cheatsheet: [],
    progress: { completed_modules: [], xp: 0, drafts: {}, quizzes_passed: [] },
    activeModule: null,
    activePhase: "learn",
    hintIndex: 0,
    cheatCategory: "Todas",
    draftTimer: null,
  };

  const SANDBOX_DEFAULT = `<!DOCTYPE html>
<html lang="es">
  <head>
    <meta charset="UTF-8">
    <title>Mi experimento HTML</title>
  </head>
  <body>
    <header>
      <h1>¡Hola desde el laboratorio!</h1>
    </header>
    <main>
      <p>Cambia este texto o usa los botones de arriba para agregar <strong>etiquetas</strong>.</p>
      <details>
        <summary>Haz clic para desplegar</summary>
        <p>Este acordeón funciona solo con HTML5.</p>
      </details>
    </main>
  </body>
</html>`;

  const SANDBOX_SNIPPETS = [
    { label: "<h1>", insert: "<h1>Título</h1>\n" },
    { label: "<p>", insert: "<p>Nuevo párrafo aquí.</p>\n" },
    { label: "<ul>", insert: "<ul>\n  <li>Elemento 1</li>\n  <li>Elemento 2</li>\n</ul>\n" },
    { label: "<a>", insert: '<a href="https://developer.mozilla.org/es/" target="_blank" rel="noopener">MDN</a>' },
    { label: "<img>", insert: '<img src="/static/img/otter-logo-square.jpg" alt="Oli la nutria" width="160" height="160">\n' },
    { label: "<details>", insert: "<details>\n  <summary>Pregunta</summary>\n  <p>Respuesta.</p>\n</details>\n" },
    { label: "<progress>", insert: '<progress value="75" max="100">75%</progress>\n' },
  ];

  // Helpers
  const $ = (id) => document.getElementById(id);

  function escapeHtml(str) {
    return String(str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function wrapPreviewHtml(raw) {
    const baseStyle = `
      <style>
        body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; color: #1f2421; line-height: 1.55; padding: 16px; margin: 0; background: #fff; }
        h1, h2, h3 { color: #0f6b6e; margin-top: 0.4em; }
        a { color: #c85a27; }
        img { max-width: 100%; height: auto; border-radius: 10px; }
        figure { margin: 12px 0; padding: 10px; background: #faf6ee; border: 1px solid #dfd5c2; border-radius: 10px; display: inline-block; }
        figcaption { font-size: 0.88em; color: #515a53; margin-top: 6px; }
        table { border-collapse: collapse; width: 100%; margin: 10px 0; }
        caption { font-weight: 700; text-align: left; margin-bottom: 6px; }
        th, td { border: 1px solid #dfd5c2; padding: 8px 10px; text-align: left; }
        th { background: #e3f1f0; color: #0a5053; }
        blockquote { border-left: 4px solid #c85a27; margin: 12px 0; padding: 6px 14px; background: #fceee6; border-radius: 0 8px 8px 0; }
        form { display: grid; gap: 8px; max-width: 340px; }
        label { font-weight: 600; font-size: 0.92em; }
        input, textarea { padding: 7px 9px; border: 1px solid #c8bba2; border-radius: 6px; font: inherit; }
        button { background: #0f6b6e; color: #fff; border: 0; padding: 8px 14px; border-radius: 6px; font-weight: 700; cursor: pointer; width: fit-content; }
        details { background: #faf6ee; border: 1px solid #dfd5c2; border-radius: 8px; padding: 8px 12px; margin: 8px 0; }
        summary { font-weight: 700; cursor: pointer; color: #0f6b6e; }
        progress { width: 220px; accent-color: #0f6b6e; }
        header, main, footer, article { margin-bottom: 10px; }
        footer { border-top: 1px dashed #c8bba2; padding-top: 8px; font-size: 0.88em; color: #515a53; }
        nav a { margin-right: 10px; font-weight: 600; }
      </style>
    `;
    const trimmed = raw.trim();
    if (trimmed.toLowerCase().includes("</head>")) {
      return trimmed.replace(/<\/head>/i, `${baseStyle}</head>`);
    }
    return `<!DOCTYPE html><html lang="es"><head><meta charset="UTF-8">${baseStyle}</head><body>${raw}</body></html>`;
  }

  function insertAtCursor(textarea, text) {
    const start = textarea.selectionStart ?? textarea.value.length;
    const end = textarea.selectionEnd ?? textarea.value.length;
    const before = textarea.value.slice(0, start);
    const after = textarea.value.slice(end);
    textarea.value = before + text + after;
    const nextPos = start + text.length;
    textarea.selectionStart = nextPos;
    textarea.selectionEnd = nextPos;
    textarea.focus();
    textarea.dispatchEvent(new Event("input"));
  }

  // API
  async function fetchJson(url, opts) {
    const res = await fetch(url, opts);
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return res.json();
  }

  async function init() {
    const [modules, cheatsheet, progress] = await Promise.all([
      fetchJson("/api/modules"),
      fetchJson("/api/cheatsheet"),
      fetchJson("/api/progress"),
    ]);
    state.modules = modules;
    state.cheatsheet = cheatsheet;
    state.progress = progress;

    bindEvents();
    renderProgressHeader();
    renderModulesGrid();
    setupSandbox();
    renderCheatsheetFilters();
    renderCheatsheet();
  }

  function switchView(viewName) {
    document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
    document.querySelectorAll(".nav-btn").forEach((b) => b.classList.remove("active"));

    const target = $(`view-${viewName}`);
    if (target) target.classList.add("active");

    const navBtn = $(`nav-${viewName}`);
    if (navBtn) navBtn.classList.add("active");

    window.scrollTo({ top: 0, behavior: "smooth" });
  }

  function renderProgressHeader() {
    const total = state.modules.length || 8;
    const done = state.progress.completed_modules.length;
    const pct = Math.round((done / total) * 100);

    $("xp-display").textContent = `${state.progress.xp} XP`;
    $("modules-done-display").textContent = `${done}/${total}`;
    $("journey-percent").textContent = `${pct}% completado`;
    $("journey-bar-fill").style.width = `${pct}%`;

    const nextMod = state.modules.find((m) => !state.progress.completed_modules.includes(m.id));
    $("btn-start-journey").textContent = nextMod
      ? done === 0
        ? "Empezar Módulo 1"
        : `Continuar: Módulo ${nextMod.order}`
      : "Repasar Módulo 1";
  }

  function renderModulesGrid() {
    const grid = $("modules-grid");
    grid.innerHTML = "";

    state.modules.forEach((mod) => {
      const isDone = state.progress.completed_modules.includes(mod.id);
      const card = document.createElement("button");
      card.type = "button";
      card.className = `module-card${isDone ? " completed" : ""}`;
      card.innerHTML = `
        <div class="module-card-top">
          <span class="module-num">Módulo ${mod.order}</span>
          <span class="module-status">${isDone ? "✓ Completado" : `+${mod.xp} XP`}</span>
        </div>
        <h3>${escapeHtml(mod.title)}</h3>
        <p>${escapeHtml(mod.subtitle)}</p>
        <div class="module-card-meta">
          <span>Aprende + Practica</span>
          <span>${mod.duration_min} min</span>
        </div>
      `;
      card.addEventListener("click", () => openModule(mod.id, "learn"));
      grid.appendChild(card);
    });
  }

  function openModule(moduleId, phase = "learn") {
    const mod = state.modules.find((m) => m.id === moduleId);
    if (!mod) return;

    state.activeModule = mod;
    state.hintIndex = 0;

    $("lesson-eyebrow").textContent = `Módulo ${mod.order} de ${state.modules.length} · ${mod.duration_min} min`;
    $("lesson-title").textContent = mod.title;
    $("lesson-subtitle").textContent = mod.subtitle;
    $("lesson-xp-tag").textContent = state.progress.completed_modules.includes(mod.id)
      ? "✓ Completado"
      : `+${mod.xp} XP`;

    $("lesson-analogy").textContent = mod.analogy;

    // Learn cards
    const cardsWrap = $("learn-cards-container");
    cardsWrap.innerHTML = "";
    mod.learn_cards.forEach((card) => {
      const el = document.createElement("article");
      el.className = "learn-card";
      el.innerHTML = `
        <h3>${escapeHtml(card.title)}</h3>
        <p>${escapeHtml(card.explanation)}</p>
        <pre class="code-block"><code>${escapeHtml(card.code_example)}</code></pre>
        <p class="live-note">${escapeHtml(card.live_note)}</p>
      `;
      cardsWrap.appendChild(el);
    });

    // Common mistake
    $("mistake-title").textContent = mod.common_mistake.title;
    $("mistake-bad").textContent = mod.common_mistake.bad_code;
    $("mistake-good").textContent = mod.common_mistake.good_code;
    $("mistake-why").textContent = mod.common_mistake.why;

    // Quick quiz
    renderQuiz(mod);

    // Practice brief
    $("practice-goal-title").textContent = mod.practice.goal_title;
    $("practice-instructions").textContent = mod.practice.instructions;
    const checklist = $("practice-checklist");
    checklist.innerHTML = "";
    mod.practice.checklist.forEach((item) => {
      const li = document.createElement("li");
      li.textContent = `• ${item}`;
      checklist.appendChild(li);
    });

    // Snippets
    const snipBar = $("snippet-bar");
    snipBar.innerHTML = "";
    mod.practice.snippets.forEach((sn) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "snippet-btn";
      btn.textContent = `+ ${sn.label}`;
      btn.addEventListener("click", () => insertAtCursor($("code-editor"), sn.insert));
      snipBar.appendChild(btn);
    });

    // Editor initial content (saved draft or starter code)
    const draft = state.progress.drafts?.[mod.id];
    const editor = $("code-editor");
    editor.value = typeof draft === "string" && draft.length > 0 ? draft : mod.practice.starter_code;
    $("live-preview").srcdoc = wrapPreviewHtml(editor.value);

    // Hide previous hints & validation
    $("hint-box").hidden = true;
    $("validation-panel").hidden = true;
    $("validation-panel").className = "validation-panel";

    setPhase(phase);
    switchView("lesson");
  }

  function renderQuiz(mod) {
    $("quiz-question").textContent = mod.quick_quiz.question;
    const optsWrap = $("quiz-options");
    optsWrap.innerHTML = "";
    const feedback = $("quiz-feedback");
    const alreadyPassed = state.progress.quizzes_passed.includes(mod.id);

    feedback.hidden = !alreadyPassed;
    if (alreadyPassed) {
      feedback.className = "quiz-feedback ok";
      feedback.textContent = `✓ Ya completaste este chequeo (+25 XP): ${mod.quick_quiz.explanation}`;
    }

    mod.quick_quiz.options.forEach((optText, idx) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "quiz-opt";
      btn.textContent = optText;
      if (alreadyPassed && idx === mod.quick_quiz.correct_index) {
        btn.classList.add("correct");
      }
      btn.addEventListener("click", async () => {
        optsWrap.querySelectorAll(".quiz-opt").forEach((b) => {
          b.classList.remove("correct", "wrong");
        });
        if (idx === mod.quick_quiz.correct_index) {
          btn.classList.add("correct");
          feedback.className = "quiz-feedback ok";
          feedback.textContent = `✓ ${mod.quick_quiz.explanation}`;
          feedback.hidden = false;
          if (!state.progress.quizzes_passed.includes(mod.id)) {
            state.progress = await fetchJson("/api/progress/quiz", {
              method: "POST",
              headers: { "Content-Type": "application/json" },
              body: JSON.stringify({ module_id: mod.id }),
            });
            renderProgressHeader();
          }
        } else {
          btn.classList.add("wrong");
          feedback.className = "quiz-feedback no";
          feedback.textContent = "Casi... ¡intenta con otra opción!";
          feedback.hidden = false;
        }
      });
      optsWrap.appendChild(btn);
    });
  }

  function setPhase(phase) {
    state.activePhase = phase;
    const isLearn = phase === "learn";
    $("tab-learn").classList.toggle("active", isLearn);
    $("tab-learn").setAttribute("aria-selected", String(isLearn));
    $("tab-practice").classList.toggle("active", !isLearn);
    $("tab-practice").setAttribute("aria-selected", String(!isLearn));

    $("phase-learn").classList.toggle("active", isLearn);
    $("phase-practice").classList.toggle("active", !isLearn);

    if (!isLearn && state.activeModule) {
      $("live-preview").srcdoc = wrapPreviewHtml($("code-editor").value);
    }
  }

  function renderValidation(container, result, mod) {
    container.hidden = false;
    container.className = `validation-panel${result.passed_all ? " success" : ""}`;

    const checksHtml = result.checks
      .map(
        (c) => `
        <li class="val-item ${c.passed ? "pass" : "fail"}">
          <span>${c.passed ? "✓" : "○"}</span>
          <div>
            <strong>${escapeHtml(c.label)}</strong>
            ${c.detail ? `<span class="val-detail">${escapeHtml(c.detail)}</span>` : ""}
          </div>
        </li>`
      )
      .join("");

    const warningsHtml =
      result.warnings && result.warnings.length > 0
        ? `<div class="val-warnings"><strong>Notas de accesibilidad y limpieza:</strong><br>${result.warnings
            .map((w) => `• ${escapeHtml(w)}`)
            .join("<br>")}</div>`
        : "";

    let nextBtnHtml = "";
    if (mod && result.passed_all) {
      const idx = state.modules.findIndex((m) => m.id === mod.id);
      const next = state.modules[idx + 1];
      if (next) {
        nextBtnHtml = `<div class="val-next-row"><button type="button" class="btn btn-primary" id="btn-next-module">Siguiente: ${escapeHtml(
          next.title
        )} →</button></div>`;
      } else {
        nextBtnHtml = `<div class="val-next-row"><button type="button" class="btn btn-primary" id="btn-finish-course">Ver mi progreso final →</button></div>`;
      }
    }

    const statsLine =
      result.total > 0
        ? `${result.score}/${result.total} pasos cumplidos${result.xp_awarded > 0 ? ` · +${result.xp_awarded} XP` : ""}`
        : `${result.stats.total_tags} etiquetas analizadas · ${result.stats.unique_tags} tipos únicos`;

    container.innerHTML = `
      <div class="val-head">
        <img src="/static/img/otter-logo-square.jpg" alt="Oli" class="note-avatar" width="48" height="48">
        <div>
          <h3>${escapeHtml(statsLine)}</h3>
          <p>${escapeHtml(result.mascot_message)}</p>
        </div>
      </div>
      ${checksHtml ? `<ul class="val-list">${checksHtml}</ul>` : ""}
      ${warningsHtml}
      ${nextBtnHtml}
    `;

    const nextBtn = $("btn-next-module");
    if (nextBtn && mod) {
      const idx = state.modules.findIndex((m) => m.id === mod.id);
      nextBtn.addEventListener("click", () => openModule(state.modules[idx + 1].id, "learn"));
    }
    const finishBtn = $("btn-finish-course");
    if (finishBtn) {
      finishBtn.addEventListener("click", () => switchView("home"));
    }
  }

  function setupSandbox() {
    const editor = $("sandbox-editor");
    editor.value = SANDBOX_DEFAULT;
    $("sandbox-preview").srcdoc = wrapPreviewHtml(editor.value);

    const snipBar = $("sandbox-snippets");
    snipBar.innerHTML = "";
    SANDBOX_SNIPPETS.forEach((sn) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "snippet-btn";
      btn.textContent = `+ ${sn.label}`;
      btn.addEventListener("click", () => insertAtCursor(editor, sn.insert));
      snipBar.appendChild(btn);
    });
  }

  function renderCheatsheetFilters() {
    const cats = ["Todas", ...new Set(state.cheatsheet.map((c) => c.category))];
    const wrap = $("cheat-filters");
    wrap.innerHTML = "";
    cats.forEach((cat) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `cat-chip${state.cheatCategory === cat ? " active" : ""}`;
      btn.textContent = cat;
      btn.addEventListener("click", () => {
        state.cheatCategory = cat;
        renderCheatsheetFilters();
        renderCheatsheet();
      });
      wrap.appendChild(btn);
    });
  }

  function renderCheatsheet() {
    const q = $("cheat-search").value.trim().toLowerCase();
    const grid = $("cheat-grid");
    grid.innerHTML = "";

    const filtered = state.cheatsheet.filter((item) => {
      const matchCat = state.cheatCategory === "Todas" || item.category === state.cheatCategory;
      const matchQ =
        !q ||
        item.tag.toLowerCase().includes(q) ||
        item.summary.toLowerCase().includes(q) ||
        item.tip.toLowerCase().includes(q) ||
        item.category.toLowerCase().includes(q);
      return matchCat && matchQ;
    });

    if (filtered.length === 0) {
      grid.innerHTML = `<p style="color: var(--ink-secondary)">No encontré etiquetas que coincidan con "${escapeHtml(
        q
      )}".</p>`;
      return;
    }

    filtered.forEach((item) => {
      const card = document.createElement("article");
      card.className = "cheat-card";
      card.innerHTML = `
        <div class="cheat-card-top">
          <span class="cheat-tag">${escapeHtml(item.tag)}</span>
          <span class="cheat-cat">${escapeHtml(item.category)}</span>
        </div>
        <p>${escapeHtml(item.summary)}</p>
        <pre class="cheat-example"><code>${escapeHtml(item.example)}</code></pre>
        <span class="cheat-tip">Tip: ${escapeHtml(item.tip)}</span>
      `;
      grid.appendChild(card);
    });
  }

  function bindEvents() {
    $("brand-home").addEventListener("click", (e) => {
      e.preventDefault();
      switchView("home");
    });

    document.querySelectorAll(".nav-btn").forEach((btn) => {
      btn.addEventListener("click", () => switchView(btn.dataset.view));
    });

    $("btn-start-journey").addEventListener("click", () => {
      const nextMod =
        state.modules.find((m) => !state.progress.completed_modules.includes(m.id)) ||
        state.modules[0];
      if (nextMod) openModule(nextMod.id, "learn");
    });

    $("btn-open-sandbox").addEventListener("click", () => switchView("sandbox"));
    $("btn-back-home").addEventListener("click", () => switchView("home"));

    $("tab-learn").addEventListener("click", () => setPhase("learn"));
    $("tab-practice").addEventListener("click", () => setPhase("practice"));
    $("btn-go-practice").addEventListener("click", () => setPhase("practice"));

    // Live preview + autosave draft
    $("code-editor").addEventListener("input", () => {
      const val = $("code-editor").value;
      $("live-preview").srcdoc = wrapPreviewHtml(val);
      if (state.activeModule) {
        clearTimeout(state.draftTimer);
        const modId = state.activeModule.id;
        state.draftTimer = setTimeout(async () => {
          state.progress.drafts[modId] = val;
          await fetch("/api/progress/draft", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ module_id: modId, html: val }),
          });
        }, 450);
      }
    });

    $("btn-reset-starter").addEventListener("click", () => {
      if (!state.activeModule) return;
      $("code-editor").value = state.activeModule.practice.starter_code;
      $("code-editor").dispatchEvent(new Event("input"));
      $("validation-panel").hidden = true;
    });

    $("btn-show-hint").addEventListener("click", () => {
      if (!state.activeModule) return;
      const hints = state.activeModule.practice.hints;
      const box = $("hint-box");
      if (hints.length === 0) return;
      const hint = hints[state.hintIndex % hints.length];
      box.textContent = `Pista ${Math.min(state.hintIndex + 1, hints.length)}: ${hint}`;
      box.hidden = false;
      state.hintIndex = (state.hintIndex + 1) % hints.length;
    });

    $("btn-show-solution").addEventListener("click", () => {
      if (!state.activeModule) return;
      $("code-editor").value = state.activeModule.practice.solution_code;
      $("code-editor").dispatchEvent(new Event("input"));
    });

    $("btn-check-code").addEventListener("click", async () => {
      if (!state.activeModule) return;
      const html = $("code-editor").value;
      const result = await fetchJson("/api/validate", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ module_id: state.activeModule.id, html }),
      });

      renderValidation($("validation-panel"), result, state.activeModule);

      if (result.passed_all) {
        state.progress = await fetchJson("/api/progress");
        renderProgressHeader();
        renderModulesGrid();
        $("lesson-xp-tag").textContent = "✓ Completado";
      }
    });

    // Sandbox
    $("sandbox-editor").addEventListener("input", () => {
      $("sandbox-preview").srcdoc = wrapPreviewHtml($("sandbox-editor").value);
    });

    $("btn-sandbox-template").addEventListener("click", () => {
      $("sandbox-editor").value = SANDBOX_DEFAULT;
      $("sandbox-editor").dispatchEvent(new Event("input"));
    });

    $("btn-sandbox-check").addEventListener("click", async () => {
      const html = $("sandbox-editor").value;
      const result = await fetchJson("/api/validate", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ html }),
      });
      renderValidation($("sandbox-validation"), result, null);
    });

    // Cheatsheet search
    $("cheat-search").addEventListener("input", renderCheatsheet);

    // Reset progress
    $("btn-reset-all-progress").addEventListener("click", async () => {
      if (!confirm("¿Seguro que quieres borrar todo tu progreso y XP?")) return;
      state.progress = await fetchJson("/api/progress/reset", { method: "POST" });
      renderProgressHeader();
      renderModulesGrid();
      switchView("home");
    });
  }

  init().catch((err) => {
    console.error("Error inicializando OtterHTML:", err);
  });
})();
