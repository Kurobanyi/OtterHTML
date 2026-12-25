import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, "..");
const htmlPath = path.join(repoRoot, "app-ui", "index.html");

const MIN_DAILY_QUESTIONS = 310;
const MIN_MODULES = 21;
const MAX_LONGEST_CORRECT_RATIO = 0.4;

function extractBank(html) {
  const scriptRegex = /<script\b[^>]*>([\s\S]*?)<\/script>/gi;
  const ctx = { window: {} };
  vm.createContext(ctx);

  let match;
  let foundDataScript = false;
  while ((match = scriptRegex.exec(html)) !== null) {
    const code = match[1];
    if (code.includes("window.OTTER_DAILY_QUESTIONS") && code.includes("window.OTTER_MODULES")) {
      // Only run the data script (skip the app logic script that only reads the globals)
      if (code.includes("window.OTTER_DAILY_QUESTIONS =") || code.includes("window.OTTER_DAILY_QUESTIONS=")) {
        vm.runInContext(code, ctx, { filename: "app-ui/index.html (data script)" });
        foundDataScript = true;
        break;
      }
    }
  }

  if (!foundDataScript) {
    throw new Error("No se encontró el bloque <script> con window.OTTER_DAILY_QUESTIONS y window.OTTER_MODULES.");
  }

  return {
    dailyQuestions: ctx.window.OTTER_DAILY_QUESTIONS,
    modules: ctx.window.OTTER_MODULES,
  };
}

function main() {
  if (!fs.existsSync(htmlPath)) {
    console.error(`ERROR: No existe el archivo ${htmlPath}`);
    process.exit(1);
  }

  const html = fs.readFileSync(htmlPath, "utf8");
  const { dailyQuestions, modules } = extractBank(html);

  const errors = [];
  const duplicates = [];

  if (!Array.isArray(dailyQuestions)) {
    errors.push("window.OTTER_DAILY_QUESTIONS no es un arreglo válido.");
  }
  if (!Array.isArray(modules)) {
    errors.push("window.OTTER_MODULES no es un arreglo válido.");
  }

  const totalQuestions = Array.isArray(dailyQuestions) ? dailyQuestions.length : 0;
  const totalModules = Array.isArray(modules) ? modules.length : 0;

  if (totalQuestions < MIN_DAILY_QUESTIONS) {
    errors.push(`Banco incompleto: OTTER_DAILY_QUESTIONS tiene ${totalQuestions} preguntas (mínimo ${MIN_DAILY_QUESTIONS}).`);
  }
  if (totalModules < MIN_MODULES) {
    errors.push(`Banco incompleto: OTTER_MODULES tiene ${totalModules} módulos (mínimo ${MIN_MODULES}).`);
  }

  const seenQuestions = new Map();
  let strictlyLongest = 0;
  let tiedLongest = 0;
  let validForLengthCheck = 0;

  if (Array.isArray(dailyQuestions)) {
    dailyQuestions.forEach((item, idx) => {
      const label = `#${idx + 1}`;
      if (!item || typeof item !== "object") {
        errors.push(`Pregunta ${label}: entrada inválida (no es un objeto).`);
        return;
      }

      const qText = typeof item.q === "string" ? item.q.trim() : "";
      if (!qText) {
        errors.push(`Pregunta ${label}: el texto 'q' está vacío o no es cadena.`);
      } else if (seenQuestions.has(qText)) {
        duplicates.push({ index: idx + 1, firstIndex: seenQuestions.get(qText), q: qText });
      } else {
        seenQuestions.set(qText, idx + 1);
      }

      if (!Array.isArray(item.opts) || item.opts.length < 2) {
        errors.push(`Pregunta ${label}: debe tener al menos 2 opciones en 'opts'.`);
        return;
      }

      const emptyOptIdx = item.opts.findIndex((o) => typeof o !== "string" || o.trim() === "");
      if (emptyOptIdx !== -1) {
        errors.push(`Pregunta ${label}: la opción ${emptyOptIdx} está vacía o no es cadena.`);
        return;
      }

      if (!Number.isInteger(item.a) || item.a < 0 || item.a >= item.opts.length) {
        errors.push(
          `Pregunta ${label}: respuesta 'a' inválida (${String(item.a)}; rango permitido 0..${item.opts.length - 1}).`
        );
        return;
      }

      const lengths = item.opts.map((o) => o.trim().length);
      const maxLen = Math.max(...lengths);
      const correctLen = lengths[item.a];
      const countAtMax = lengths.filter((len) => len === maxLen).length;

      validForLengthCheck++;
      if (correctLen === maxLen && countAtMax === 1) {
        strictlyLongest++;
      } else if (correctLen === maxLen) {
        tiedLongest++;
      }
    });
  }

  if (duplicates.length > 0) {
    duplicates.forEach((d) => {
      errors.push(`Pregunta duplicada #${d.index} (igual a #${d.firstIndex}): "${d.q}"`);
    });
  }

  const longestRatio = totalQuestions > 0 ? strictlyLongest / totalQuestions : 0;
  const longestPct = (longestRatio * 100).toFixed(2);
  if (longestRatio > MAX_LONGEST_CORRECT_RATIO) {
    errors.push(
      `Sesgo de longitud: la opción correcta es estrictamente la más larga en ${strictlyLongest}/${totalQuestions} (${longestPct}%), superando el umbral máximo de ${(MAX_LONGEST_CORRECT_RATIO * 100).toFixed(0)}%.`
    );
  }

  console.log("=== Validación del banco de preguntas OtterHTML ===");
  console.log(`Preguntas diarias:       ${totalQuestions} (mínimo ${MIN_DAILY_QUESTIONS})`);
  console.log(`Módulos:                 ${totalModules} (mínimo ${MIN_MODULES})`);
  console.log(`Duplicados:              ${duplicates.length}`);
  console.log(`Evaluadas por longitud:  ${validForLengthCheck}`);
  console.log(`Correcta más larga:      ${strictlyLongest}/${totalQuestions} (${longestPct}%) [máximo permitido: 40.00%]`);
  console.log(`Empate en más larga:     ${tiedLongest}/${totalQuestions}`);
  console.log(`Errores detectados:      ${errors.length}`);

  if (errors.length > 0) {
    console.error("\nDetalles de errores:");
    errors.forEach((err) => console.error(`  - ${err}`));
    process.exit(1);
  }

  console.log("\nOK: Todas las validaciones pasaron correctamente.");
}

main();
