<div align="center">
  <img src="static/img/otter-logo-square.jpg" alt="OtterHTML" width="160" height="160" />
  <h1>OtterHTML v1.8.0</h1>
  <p><strong>Aplicación de escritorio local para aprender HTML5, CSS3 y JavaScript desde cero, con lógica base, módulos guiados, validador integrado, laboratorio en vivo, temas visuales y autoactualizador</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Version-1.8.0-informational" alt="Version 1.8.0" />
    <img src="https://img.shields.io/badge/Tauri%20v2-Desktop-orange?logo=tauri&logoColor=white" alt="Tauri v2 Desktop" />
    <img src="https://img.shields.io/badge/HTML5-9%20M%C3%B3dulos-E34F26?logo=html5&logoColor=white" alt="HTML5 9 Módulos" />
    <img src="https://img.shields.io/badge/CSS3-6%20M%C3%B3dulos-1572B6?logo=css3&logoColor=white" alt="CSS3 6 Módulos" />
    <img src="https://img.shields.io/badge/JavaScript-6%20M%C3%B3dulos-D9A404?logo=javascript&logoColor=white" alt="JavaScript 6 Módulos" />
    <img src="https://img.shields.io/badge/Reto%20Diario-310%20Preguntas-0F6B6E" alt="Reto Diario 310 Preguntas" />
    <img src="https://img.shields.io/badge/Aprendizaje-Local%20Offline%20%2B%20Auto--Update-success" alt="Aprendizaje local con autoactualizador" />
    <img src="https://img.shields.io/badge/License-MIT-green" alt="MIT License" />
  </p>
</div>

---

## ⚡ ¿Qué es OtterHTML?

**OtterHTML** es una aplicación educativa para principiantes que quieren aprender **HTML5, CSS3 y JavaScript** paso a paso en una interfaz limpia y legible.

Todo el aprendizaje funciona **sin conexión a internet**: no requiere servidores propios ni cuentas, y guarda tu progreso localmente mediante `localStorage`. La aplicación únicamente se conecta a **GitHub Releases** para buscar y descargar actualizaciones firmadas con Minisign.

El proyecto se distribuye en dos piezas ligeras:

| Componente | Función |
|---|---|
| `app-ui/index.html` | Interfaz de la app (estilos, logo embebido, 21 módulos, comandos, buscador global `Ctrl+K`, sandbox con consola y validador local HTML/CSS/JS), incluida dentro del ejecutable. |
| `src-tauri/` | Aplicación nativa de escritorio en **Rust + Tauri v2** (ventana propia con WebView del sistema, diálogos nativos de guardado/importación y apertura segura de enlaces HTTPS permitidos). |

---

## 🚀 Módulos y Capacidades

### 1. 🧱 Pista HTML5 (9 Módulos)
Cada módulo sigue el ciclo **1. Aprende** (analogía cotidiana, ejemplos anotados, error común y chequeo rápido `+25 XP`) → **2. Practica** (editor en vivo con botones rápidos, pistas graduadas, solución y revisión local):
* **M1 · Tu primera página** — `<!DOCTYPE html>`, `<html>`, `<head>`, `<title>`, `<body>`, `<h1>`, `<p>` (`+100 XP`).
* **M2 · Títulos, párrafos y énfasis** — Jerarquía `<h1>`–`<h6>`, `<strong>`, `<em>`, `<blockquote>` (`+120 XP`).
* **M3 · Listas y orden** — `<ul>`, `<ol>`, `<li>` y listas de definiciones `<dl>/<dt>/<dd>` (`+120 XP`).
* **M4 · Enlaces e imágenes accesibles** — `<a>`, `<img>` con `alt`, `<figure>` y `<figcaption>` (`+140 XP`).
* **M5 · Tablas para datos reales** — `<table>`, `<caption>`, `<thead>`, `<tbody>`, `<th scope="col">`, `<td>` (`+140 XP`).
* **M6 · Formularios y botones** — `<form>`, `<label for>`, `<input type="email" required>`, `<button type="submit">` (`+160 XP`).
* **M7 · HTML5 semántico y accesibilidad** — `<header>`, `<nav>`, `<main>`, `<article>`, `<footer>`, `<time>` (`+170 XP`).
* **M8 · Etiquetas modernas y depuración** — `<details>/<summary>`, `<progress>`, `<meter>`, `<picture>` (`+200 XP`).
* **M9 · Proyecto HTML5: tu web completa** — Reto integrador de **21 comprobaciones** uniendo estructura semántica, accesibilidad, listas, acordeón nativo y formulario antes de pasar a CSS3 (`+300 XP`).

### 2. 🎨 Pista CSS3 (6 Módulos)
* **M10 · Tu primer estilo CSS** — Reglas dentro de `<style>`, `color` y `background-color` (`+120 XP`).
* **M11 · Selectores, clases e IDs** — `.clase` y `#id` aplicados con precisión (`+140 XP`).
* **M12 · Tipografía y lectura cómoda** — `font-family`, `font-size`, `line-height` y `text-align` (`+140 XP`).
* **M13 · El modelo de caja (Box Model)** — `padding`, `border`, `margin` y `border-radius` (`+160 XP`).
* **M14 · Flexbox: alinea sin sufrir** — `display: flex`, `gap`, `justify-content`, `align-items` (`+180 XP`).
* **M15 · Diseño adaptable y Hover** — `transition`, `:hover` y `@media (max-width: 600px)` (`+200 XP`).

### 3. ⚡ Pista JavaScript (6 Módulos)
* **M16 · Tu primer script JS** — `<script>`, `const`, `let` y `console.log()` con consola integrada en la vista previa (`+140 XP`).
* **M17 · Funciones y decisiones** — `function`, parámetros, `if` / `else`, `===` y `return` (`+160 XP`).
* **M18 · Conecta JS con HTML (DOM)** — `document.querySelector()`, `textContent` y `classList` (`+180 XP`).
* **M19 · Eventos: responde al usuario** — `addEventListener("click", ...)` con contador interactivo real (`+180 XP`).
* **M20 · Arrays y bucles** — `forEach`, `document.createElement()` y `appendChild()` (`+200 XP`).
* **M21 · Proyecto final: lista de tareas** — Mini app real combinando HTML5 accesible, CSS3 y JavaScript con `submit` y `event.preventDefault()` (`+300 XP`).

### 4. 🧪 Laboratorio Libre (Sandbox en Vivo)
* **Vista previa instantánea:** Renderizado en tiempo real dentro de un `<iframe sandbox="allow-scripts">` que se actualiza con cada tecla.
* **Consola JS integrada:** Muestra `console.log()`, `console.warn()`, `console.error()` y errores de ejecución de JavaScript directamente dentro de la vista previa sin abrir DevTools.
* **Vista previa responsive real (`100%`, `1280 px`, `768 px`, `375 px`):** Renderiza cada ancho exacto y lo escala automáticamente con `transform: scale(...)` cuando el contenedor es más estrecho, tanto en `Laboratorio` como en `Paso 2 · Practica`.
* **Autoguardado local, `Limpiar`, `Descargar .html ↓` y `Exportar .zip ↓`:** Conserva tu trabajo en `localStorage` y exporta tu proyecto mediante diálogo nativo de Windows como un único `mi-pagina.html` o como un paquete `proyecto-otterhtml.zip` separado en `index.html`, `styles.css` y `app.js` (respetando comentarios HTML y bloques `application/ld+json` o `module`).
* **Buscador global `Ctrl+K` y calendario heatmap de estudio:** Navega al instante entre vistas, módulos, retos y referencias de código, y visualiza tu constancia de las últimas 12 semanas en `progress.study_days`.
* **Plantillas guiadas exportables:** carga con un clic 4 plantillas listas (*Portfolio minimal*, *Landing de producto*, *Tabla responsive* y *Formulario de contacto*).
* **Proyectos guiados combinados (HTML + CSS + JS):** panel compacto **Proyectos guiados** con 3 mini-proyectos completos (*Lista de tareas interactiva*, *Calculadora básica* y *Filtro de búsqueda en vivo*) listos para abrir en el editor, comprobar requisitos con checklist automática (DOM + prueba en vivo en `<iframe sandbox="allow-scripts">`) y guardar como archivo `.html` único.
* **Retos prácticos evaluados en el DOM:** 8 retos reales (con títulos y enunciados disponibles también en inglés) comprobados de forma segura con `DOMParser` e `<iframe sandbox="allow-scripts">` + `postMessage`.
* **Inspector CSS interactivo:** panel compacto en el laboratorio con modos `Flexbox`, `Grid` y `Box Model`, controles en vivo (`display`, `justify-content`, `align-items`, `gap`, `grid-template-columns`, `padding`, `border-radius`), vista previa con 4 cajas, código CSS generado en tiempo real y botones para copiar o insertar en el editor.
* **Linter básico de accesibilidad en vivo:** avisa mientras editas o validas sobre `<img>` sin `alt`, `<button>` vacío sin `aria-label`, `<input>` sin `<label>` asociado y saltos de jerarquía de encabezados (`h1`→`h3`).

### 5. ✅ Validador Local de HTML, CSS y JS
* Comprueba etiquetas HTML abiertas, cerradas y anidadas en orden (tratando `<script>` y `<style>` como bloques de texto crudo para que operadores como `<` y `>` en JS no generen falsos errores).
* Ignora comentarios (`/* ... */` y `// ...`) al evaluar retos para evitar falsos positivos con las pistas del código inicial.
* Revisa llaves `{ }` balanceadas, selectores y propiedades dentro de `<style>`.
* Verifica delimitadores `{ }`, `( )`, `[ ]` balanceados (ignorando cadenas y comentarios) y patrones clave dentro de `<script>`.
* Detecta problemas básicos de accesibilidad (múltiples `<h1>`, imágenes `<img>` sin `alt` o vacías).

### 6. ⚡ Preguntas Rápidas — Reto Diario (310 Preguntas)
* **Banco de 310 preguntas únicas** (**110 HTML5**, **100 CSS3** y **100 JavaScript**) con rotación determinista por fecha local.
* **Límite de 10 preguntas por día:** cada día del mes (`1–31`) recibe un bloque distinto de 10 preguntas (**0 repeticiones en todo el mes**), con opciones mezcladas automáticamente, explicación inmediata (`+10 XP` por acierto), bono diario (`+25 XP`) y racha de días.
* **Repaso de errores:** cada pregunta fallada en el reto diario se programa automáticamente para el día siguiente y aparece en el botón **Repasar (N)**. Cada sesión muestra hasta 10 preguntas pendientes (las más atrasadas primero) con opciones mezcladas y sin afectar XP ni racha diaria: al acertar avanza `+3 días` → `+7 días` → se elimina de la cola; al fallar reinicia a `+1 día`. Los respaldos anteriores sin `repaso` siguen siendo compatibles al importar.
* **Modo simulacro de examen con temporizador e historial visual:** botón **Simulacro (20 preguntas · 15 min)** con selector de ruta (`Todas`, `HTML`, `CSS`, `JS`), cronómetro en vivo `MM:SS` con alerta visual bajo 2 minutos, cierre automático al llegar a `00:00`, resumen de puntaje/porcentaje/aprobado (`>=70%`), tiempo usado, desglose por tema, repaso de falladas e **historial persistente (`sim_history`, últimos 20 intentos)** con mini gráfica de barras (`>=70%` en verde / `<70%` en acento) y tabla compacta. No altera tu racha ni las 10 diarias.
* **Atajos de teclado en Reto Diario, Repaso y Simulacro:** elige opciones con `1`–`4`, avanza a la siguiente pregunta con `Enter` una vez respondida y alterna el marcador con `S` (ignorando campos de texto y teclas con `Ctrl`/`Alt`/`Meta`), con leyenda discreta `1–4 · Enter · S`.
* **Notas personales y marcadores por pregunta:** en el Reto Diario, Repaso y Simulacro puedes marcar preguntas con estrella (`☆`) o guardar una nota breve (almacenadas en `notas` y `marcadas` dentro de `localStorage`, compatibles con respaldos anteriores) y consultarlas desde el modal **Notas / Marcadas**.
* **Puntos débiles por tema:** el panel inferior del Reto Diario muestra el porcentaje de acierto por tema (`HTML`, `CSS` y `JavaScript`) ordenado del más bajo al más alto. Solo cuenta las respuestas del Reto Diario (no del repaso); si un tema tiene menos de 5 respuestas aparece al final como *«Aún sin datos suficientes»*.
* **Reportar error en esta pregunta:** en el Reto Diario y en el modo de repaso incluye un enlace discreto que abre en pestaña nueva un issue pre-rellenado en GitHub Issues con la pregunta, el tema y una plantilla breve (requiere cuenta de GitHub).
* **Validación automática de preguntas en CI:** el script `scripts/validate-questions.mjs` (Node.js puro, sin dependencias externas) verifica antes de cada release que no haya preguntas duplicadas, opciones vacías, índices inválidos, bancos incompletos ni sesgo de longitud en la respuesta correcta (`<= 40%`).
* **Constancia de estudio personal:** al completar todos los módulos de una ruta (`HTML5`, `CSS3` o `JavaScript`) aparece el botón **Descargar constancia**, que genera un archivo `.html` autocontenido e imprimible (CSS `@page`/`@media print`, fecha local y nombre escapado). Incluye el aviso *«Constancia de estudio personal. No es una certificación oficial»*.
* **Saludo y perfil local (`¿Cómo te llamas?`):** solicita el nombre del usuario y permite elegir entre **30 iconos de usuario** (Guacamaya, León, Tigre, Panda, Zorro, Perezoso, Rana, Pingüino, Koala, Mono, Elefante, Jirafa, Búho, Conejo, Erizo, Mapache, Nutria, Ardilla, Gato, Perro, Tortuga, Oso, Cebra, Hipopótamo, Rinoceronte, Ciervo, Flamenco, Cocodrilo, Tucán y Delfín) en su primera visita —editable en cualquier momento desde la barra superior— para personalizar la interfaz y el reto diario en `localStorage`.
* **Barra de progreso superior y timbre suave:** barra fija en la parte superior que muestra el avance general en todo momento (`completed/21`), acompañada de un timbre corto generado con **Web Audio API** (sin archivos de audio externos) al completar módulos o las 10 preguntas diarias, con botón de silencio (`🔊`/`🔇`).
* **Interfaz en 10 idiomas y contenido introductorio en inglés:** selector discreto en la barra superior (guardado en `otter_html_lang_v1` en `localStorage`, con `es` por defecto) con los mismos 10 idiomas de OtterSwiss: **Español (`es`), English (`en`), Português (`pt`), Français (`fr`), Deutsch (`de`), Italiano (`it`), 日本語 (`ja`), 中文 (`zh`), Lietuvių (`lt`) e हिन्दी (`hi`)**. Al elegir inglés (`en`), el bloque **Paso 0 (La lógica detrás de HTML)** y los títulos y resúmenes breves de los **21 módulos** se muestran en inglés mediante `OTTER_EN_MODULES`, mientras el cuerpo detallado y las 310 preguntas permanecen en español con aviso informativo.
* **Respaldo local (`Exportar progreso` / `Importar progreso`):** descarga y restaura tu progreso (`otter_html_local_progress_v1`, incluyendo `sim_history`) y el borrador del laboratorio (`otter_html_sandbox_draft_v1`) en un archivo `OtterHTML-progreso-AAAA-MM-DD.json` (`formato: 1`), con límite de 10 MB, validación estricta de tipos, compatibilidad con respaldos antiguos sin `stats`, `repaso`, `notas`, `marcadas` o `sim_history`, o con IDs de módulos antiguos, y confirmación antes de reemplazar.

### 7. 📚 Comandos (38 Referencias)
* **18 etiquetas de HTML5**, **10 propiedades de CSS3** y **10 conceptos clave de JavaScript** con buscador instantáneo, filtro jerárquico por lenguaje (`HTML5`, `CSS3`, `JavaScript`) + subcategorías y ejemplos listos para copiar.

---

## 🛡️ Filosofía Local y Privacidad

Por diseño, OtterHTML **NO**:
- Realiza llamadas a APIs externas para el aprendizaje.
- Levanta servidores locales ni abre puertos en tu equipo.
- Recopila telemetría ni envía tu código fuera de tu computadora.

Para la ventana nativa y el autoactualizador firmado con Minisign, el proyecto **SÍ**:
- Incluye dependencias de Rust (`tauri`, `tauri-plugin-updater`, `serde`, `serde_json`) en `src-tauri/Cargo.toml`.
- Consulta **GitHub Releases** únicamente para verificar y descargar actualizaciones firmadas.

---

## 🛠️ Uso y Compilación

### Usuarios (Windows 10/11)
Descarga `OtterHTML.exe` (portable) o el instalador `OtterHTML_1.8.0_x64-setup.exe` desde [Releases](https://github.com/Kurobanyi/OtterHTML/releases) y ábrelo. Es una app de escritorio nativa con su propia ventana, sin navegador externo; el aprendizaje funciona sin conexión y solo consulta GitHub Releases para buscar actualizaciones firmadas con Minisign.

> **Aviso de SmartScreen:** al no contar con firma EV/OV comercial, Windows puede mostrar «Editor desconocido» al ejecutar el instalador. Verifica la integridad antes de abrirlo.

### Compilar desde el código
```bash
git clone https://github.com/Kurobanyi/OtterHTML.git
cd OtterHTML
cargo install tauri-cli --version "^2" --locked
cargo tauri build
```

---

## 📄 Licencia

Distribuido bajo licencia [MIT](LICENSE).
