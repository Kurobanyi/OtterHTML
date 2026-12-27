#!/usr/bin/env node
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const htmlPath = path.join(__dirname, "..", "app-ui", "index.html");
const src = fs.readFileSync(htmlPath, "utf8");

// Extraer directamente las funciones reales desde app-ui/index.html
const match = src.match(
  /function parseHtmlAttrs\(attrText\)[\s\S]*?function splitHtmlCssJs\(raw\)[\s\S]*?\n    \}/
);
assert.ok(match, "No se encontraron parseHtmlAttrs/splitHtmlCssJs en app-ui/index.html");

const { splitHtmlCssJs, hasStylesheetLink, hasScriptSrcTag } = new Function(
  `${match[0]}; return { splitHtmlCssJs, hasStylesheetLink, hasScriptSrcTag };`
)();

const vpMatch = src.match(
  /const VP_WIDTHS = \{[\s\S]*?function applyPreviewViewport\(frame, mode\)[\s\S]*?\n    \}/
);
assert.ok(vpMatch, "No se encontró applyPreviewViewport en app-ui/index.html");
const { applyPreviewViewport } = new Function(
  `${vpMatch[0]}; return { applyPreviewViewport };`
)();

const byName = (files) => Object.fromEntries(files.map((f) => [f.name, f.content]));

// --- Caso 1: texto "styles.css" / "app.js" en el cuerpo o en comentarios NO cuenta como etiqueta real ---
{
  const input = [
    "<!DOCTYPE html>",
    '<html lang="es">',
    "<head>",
    "  <title>Guía de styles.css y app.js</title>",
    '  <!-- <link rel="stylesheet" href="styles.css" /> -->',
    '  <!-- <script src="app.js"></' + "script> -->",
    "  <style>h1 { color: teal; }</style>",
    "</head>",
    "<body>",
    "  <p>En este proyecto crearemos styles.css y app.js desde cero.</p>",
    "  <script>console.log('hola');</" + "script>",
    "</body>",
    "</html>",
  ].join("\n");

  const out = byName(splitHtmlCssJs(input));
  assert.ok(hasStylesheetLink(out["index.html"], "styles.css"), "Debe insertar <link rel='stylesheet' href='styles.css'> real");
  assert.ok(hasScriptSrcTag(out["index.html"], "app.js"), "Debe insertar <script src='app.js'> real");
  assert.equal(out["styles.css"].trim(), "h1 { color: teal; }");
  assert.equal(out["app.js"].trim(), "console.log('hola');");
}

// --- Caso 1b: si ya existen etiquetas reales (en cualquier orden de atributos o con ./ y query), no las duplica ---
{
  const input = [
    "<!DOCTYPE html>",
    "<html>",
    "<head>",
    '  <link href="./styles.css?v=2" rel="preload stylesheet">',
    "</head>",
    "<body>",
    "  <h1>Listo</h1>",
    '  <script defer src="./app.js?v=2"></' + "script>",
    "</body>",
    "</html>",
  ].join("\n");

  const out = byName(splitHtmlCssJs(input));
  assert.equal((out["index.html"].match(/<link\b/gi) || []).length, 1, "No debe duplicar <link>");
  assert.equal((out["index.html"].match(/<script\b/gi) || []).length, 1, "No debe duplicar <script>");
}

// --- Caso 2: respeta comentarios, no extrae JSON-LD ni type="module", y no reformatea el resto del HTML ---
{
  const commentedScript = "<!-- <script>alert('NO EXTRAER');</" + "script> <style>body{display:none}</style> -->";
  const jsonLd = '<script type="application/ld+json">\n  {"@context":"https://schema.org","name":"Demo app.js"}\n  </' + "script>";
  const moduleScript = '<script type="module">import x from "./x.js";</' + "script>";
  const classicTyped = '<script type="text/javascript; charset=utf-8">window.ok = 1;</' + "script>";
  const untyped = "<script>window.ok += 1;</" + "script>";
  const preservedSpacing = "    <main   data-keep=\"true\">\n        <p>  Espacios   intactos  </p>\n    </main>";

  const input = [
    "<!DOCTYPE html>",
    "<html>",
    "<head>",
    `  ${jsonLd}`,
    "</head>",
    "<body>",
    `  ${commentedScript}`,
    preservedSpacing,
    `  ${moduleScript}`,
    `  ${classicTyped}`,
    `  ${untyped}`,
    "</body>",
    "</html>",
  ].join("\n");

  const out = byName(splitHtmlCssJs(input));
  assert.ok(out["index.html"].includes(commentedScript), "Los comentarios con <script>/<style> deben quedar intactos");
  assert.ok(out["index.html"].includes(jsonLd), "JSON-LD debe permanecer en index.html");
  assert.ok(out["index.html"].includes(moduleScript), "script type='module' debe permanecer en index.html");
  assert.ok(out["index.html"].includes(preservedSpacing), "El resto del HTML no debe reformatearse");
  assert.ok(!out["app.js"].includes("NO EXTRAER"), "No debe extraer scripts dentro de comentarios");
  assert.ok(!out["app.js"].includes("schema.org"), "No debe mover JSON-LD a app.js");
  assert.ok(!out["app.js"].includes("import x"), "No debe mover type='module' a app.js");
  assert.ok(!out["styles.css"].includes("display:none"), "No debe extraer <style> dentro de comentarios");
  assert.ok(out["app.js"].includes("window.ok = 1;"), "Debe extraer type='text/javascript'");
  assert.ok(out["app.js"].includes("window.ok += 1;"), "Debe extraer <script> sin type");
  assert.ok(hasScriptSrcTag(out["index.html"], "app.js"), "Debe enlazar app.js aunque 'app.js' aparezca en JSON-LD");
}

// --- Caso 3: cálculo de anchos reales y transform scale en vista previa (panel de 560 px) ---
{
  const makeFakeDom = (stageWidth, stageHeight = 500) => {
    const classSet = () => {
      const s = new Set();
      return {
        add: (...a) => a.forEach((x) => s.add(x)),
        remove: (...a) => a.forEach((x) => s.delete(x)),
        has: (x) => s.has(x),
      };
    };
    const stage = { clientWidth: stageWidth, clientHeight: stageHeight };
    const wrap = { classList: classSet(), style: {}, parentElement: stage };
    const frame = {
      dataset: {},
      classList: classSet(),
      style: {},
      closest: (sel) => (sel === ".preview-scale-wrap" ? wrap : sel === ".preview-stage" ? stage : null),
    };
    return { stage, wrap, frame };
  };

  // En una ventana de 1280px, el panel de vista previa suele medir ~560px (availW = 536px)
  const { wrap, frame } = makeFakeDom(560, 500);

  // Móvil (375px): cabe sin escalar, debe medir exactamente 375px (NO 560px)
  applyPreviewViewport(frame, "mobile");
  assert.equal(frame.style.width, "375px");
  assert.equal(wrap.style.width, "375px");
  assert.equal(frame.style.transform, "none");

  // 768px: no cabe en 536px -> renderiza a 768px reales y escala con transform
  applyPreviewViewport(frame, "w768");
  assert.equal(frame.style.width, "768px");
  assert.equal(wrap.style.width, "536px");
  assert.match(frame.style.transform, /^scale\(0\.69/);

  // 1280px: no cabe en 536px -> renderiza a 1280px reales y escala con transform (sin cortarse)
  applyPreviewViewport(frame, "w1280");
  assert.equal(frame.style.width, "1280px");
  assert.equal(wrap.style.width, "536px");
  assert.match(frame.style.transform, /^scale\(0\.41/);

  // 100%: vuelve a modo fluido sin transform
  applyPreviewViewport(frame, "desktop");
  assert.equal(frame.style.width, "");
  assert.equal(frame.style.transform, "");
  assert.equal(wrap.classList.has("is-fixed"), false);
}

console.log("[OK] Todos los tests de OtterHTML (splitHtmlCssJs + viewport 375/768/1280) pasaron.");
