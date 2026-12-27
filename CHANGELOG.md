# Changelog

Todos los cambios notables de **OtterHTML** se documentan en este archivo.

## [v1.8.0] - 2026-12-26

### Agregado
- **Suite de pruebas automatizadas (`scripts/test-split-html.mjs`):** cubre detección real de `<link>`/`<script>`, comentarios HTML, scripts `application/ld+json` y `module`, preservación de formato HTML y cálculo de escalado responsive (`375`, `768`, `1280` px).
- **Buscador global `Ctrl+K`, vista previa responsive (`100%`, `1280 px`, `768 px`, `375 px`), exportación `.zip` pura (HTML/CSS/JS), traducciones EN de retos y calendario heatmap local (`progress.study_days`)** en `app-ui/index.html`.

### Corregido
- **Exportación `.zip` (`splitHtmlCssJs` en `app-ui/index.html`):** ahora comprueba la existencia de etiquetas reales `<link rel="stylesheet" href="styles.css">` y `<script src="app.js">` fuera de comentarios HTML, respeta comentarios (`<!-- ... -->`), extrae únicamente `<script>` sin `type` o con `type="text/javascript"` (sin mover `application/ld+json` ni `module` a `app.js`) y evita reformatear el resto del HTML.
- **Vista previa responsive (`applyPreviewViewport` y `.preview-scale-wrap`):** cada modo (`375`, `768`, `1280` px) renderiza su ancho real y se escala con `transform: scale(...)` dentro de `.preview-stage` cuando no cabe, evitando que «Móvil» se estire a 560 px o que «1280 px» se corte por los lados.

## [v1.7.0] - 2026-12-25

### Agregado
- **Historial de simulacros con gráfica visual de evolución (`progress.sim_history`):** guarda automáticamente hasta los 20 simulacros más recientes (`{ fecha, ruta, ok, total, pct, seg }`) con validación estricta al cargar e importar respaldos (compatible con respaldos anteriores sin `sim_history`), acompañado de una mini gráfica de barras con umbral visual del `70%` (verde `>=70%` / acento `<70%`) y tabla compacta.
- **Atajos de teclado en Reto Diario, Repaso y Simulacro:** listener global `keydown` que ignora campos editables (`INPUT`, `TEXTAREA`, `SELECT`, `[contenteditable]`) y teclas modificadoras (`Ctrl`/`Alt`/`Meta`), permitiendo elegir opciones con `1`–`4`, avanzar con `Enter` tras responder y alternar marcador con `S`, junto a una leyenda discreta (`1–4 · Enter · S`).
- **3 mini-proyectos guiados combinados (HTML + CSS + JS) en el Laboratorio:** nuevo panel **Proyectos guiados** con *Lista de tareas interactiva*, *Calculadora básica* y *Filtro de búsqueda en vivo*, listos para abrir en el editor, verificar requisitos mediante checklist automática + prueba en `<iframe sandbox="allow-scripts">` y descargar como `.html` único.
- **Contenido introductorio en inglés (`OTTER_EN_MODULES`):** traducciones completas al inglés para el bloque **Paso 0 (La lógica detrás de HTML)** (incluyendo los diagramas) y los títulos y resúmenes breves de los **21 módulos** cuando el idioma seleccionado es `en`, manteniendo intacto el banco de 310 preguntas en español y su aviso informativo.

### Modificado
- Diccionario `OTTER_I18N` ampliado con paridad exacta en los **10 idiomas** (`es, en, pt, fr, de, it, ja, zh, lt, hi`) para todas las etiquetas nuevas.

## [v1.6.0] - 2026-12-25

### Agregado
- **Interfaz en 10 idiomas (`OTTER_I18N`):** selector de idioma en la barra superior (`es`, `en`, `pt`, `fr`, `de`, `it`, `ja`, `zh`, `lt`, `hi`) persistido en `otter_html_lang_v1` (por defecto `es`), con avisos honestos cuando el idioma es distinto de español indicando que el contenido educativo y las preguntas permanecen en español.
- **Inspector CSS interactivo:** panel compacto en el laboratorio libre con modos `Flexbox`, `Grid` y `Box Model`, controles en vivo (`display`, `justify-content`, `align-items`, `gap`, `grid-template-columns`, `padding`, `border-radius`), vista previa con 4 cajas, CSS generado en tiempo real, botón **Copiar CSS** y botón **Insertar en el editor**.
- **3 nuevos retos prácticos de JavaScript en el sandbox (5 → 8):** filtrado de arrays con `.filter()`, evento `input` con actualización en vivo del DOM y guardado/lectura de estado o `localStorage` (evaluado de forma segura dentro de `<iframe sandbox="allow-scripts">` con shim en memoria).
- **Notas de release automáticas en GitHub Actions:** el workflow de release Windows extrae la sección correspondiente del tag actual desde `CHANGELOG.md` (o genera un resumen fallback) y la envía a `softprops/action-gh-release` mediante `body_path`.

## [v1.5.0] - 2026-12-25

### Agregado
- **Modo simulacro de examen:** 20 preguntas con temporizador de 15 minutos, selector de ruta (`Todas`, `HTML`, `CSS`, `JS`), alerta visual bajo 2 minutos, cierre automático en `00:00`, resumen de puntaje/porcentaje/aprobado (`>=70%`), desglose por tema y repaso de falladas.
- **Notas personales y marcadores por pregunta:** editor inline y modal **Notas / Marcadas** persistidos en `progress.notas` y `progress.marcadas` (compatible con respaldos anteriores).
- **Retos prácticos evaluados en el DOM:** 5 retos iniciales en el laboratorio libre comprobados con `DOMParser` e `<iframe sandbox="allow-scripts">` + `postMessage`.
- **Plantillas guiadas exportables:** 4 plantillas (*Portfolio minimal*, *Landing de producto*, *Tabla responsive* y *Formulario de contacto*) listas para cargar y descargar como `.html` con `Blob`.
- **Linter básico de accesibilidad en vivo:** detecta `<img>` sin `alt`, `<button>` vacío sin `aria-label`, `<input>` sin `<label>` asociado y saltos de jerarquía de encabezados.

### Modificado
- Versión actualizada a `1.5.0` en `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `app-ui/index.html` y `README.md`.

## [v1.4.0] - 2026-12-25

### Agregado
- **Validación automática de preguntas en CI:** script `scripts/validate-questions.mjs` ejecutado antes de cada build de release (sin dependencias externas).
- **Reporte de errores en preguntas:** enlace discreto que abre un issue pre-rellenado en GitHub Issues con la pregunta y el tema.
- **Respaldo local JSON:** exportación e importación de progreso y borrador del laboratorio (`formato: 1`, límite de 10 MB, tolerancia a IDs de módulos antiguos).
- **Repaso de errores y puntos débiles por tema:** cola de repaso espaciado (`+1`, `+3`, `+7` días) y panel de porcentaje de acierto por tema en el Reto Diario.
- **Constancia de estudio personal:** descarga en HTML autocontenido e imprimible al completar una ruta (`HTML5`, `CSS3` o `JavaScript`).

### Modificado
- Configuración de CSP en Tauri, correcciones de documentación legal/SmartScreen en `README.md` y versión actualizada a `1.4.0`.
