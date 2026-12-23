# OtterHTML

Aplicación interactiva en **Rust (Axum)** para aprender **HTML5 desde cero** con una interfaz amigable (*para principiantes*).

## Características
- **9 módulos guiados** (incluyendo un **Proyecto final** de página web completa) con formato de 2 pasos: **1. Aprende** (analogías, ejemplos, errores comunes y chequeo rápido) → **2. Practica** (editor en vivo con vista previa y pistas graduadas).
- **Validador HTML propio en Rust** (`src/validator.rs`) que verifica etiquetas balanceadas, accesibilidad (`alt`, único `<h1>`, `label`+`for`) y cada reto.
- **Laboratorio libre** para experimentar con HTML5.
- **Chuleta rápida** con buscador y filtros por categoría.
- **Progreso persistente** en `data/progress.json` (XP, borradores y módulos completados).

## Cómo ejecutarlo localmente

```bash
cargo run
```

Luego abre `http://localhost:3000` en tu navegador.
