# OtterHTML

Aplicación **100% local y sin API** (como **Mecanet**) para aprender **HTML5 desde cero** con una interfaz amigable para principiantes.

## Características
- **Sin servidor, sin internet, sin API:** toda la app vive dentro de [`OtterHTML.html`](OtterHTML.html) (CSS, logo embebido, 9 módulos, chuleta rápida y validador HTML).
- **9 módulos guiados** (incluyendo un **Proyecto final** de página web completa) con formato de 2 pasos: **1. Aprende** → **2. Practica**.
- **Validador HTML local en tu navegador:** revisa etiquetas balanceadas, accesibilidad (`alt`, único `<h1>`, `label`+`for`) y cada reto al instante.
- **Progreso guardado localmente** en `localStorage` (XP, borradores, quizzes y módulos completados).
- **Lanzador nativo en Rust (`src/main.rs`) sin dependencias externas** que embebe la app y la abre directamente en tu navegador predeterminado.

## Cómo usarla

**Opción 1 (la más rápida):** haz doble clic en `OtterHTML.html` y listo.

**Opción 2 (con Rust):**
```bash
cargo run
```
Compila al instante sin descargar crates y abre `OtterHTML.html` automáticamente.
