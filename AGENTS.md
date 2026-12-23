---
description: Reglas del proyecto OtterHTML y estándar obligatorio para mensajes de commit en Git.
---

# Reglas del Proyecto OtterHTML

## Regla de Commits en Git (Obligatoria)

- **En cada commit se debe especificar explícitamente qué se agregó** (y, cuando corresponda, qué se corrigió o modificó).
- No uses mensajes genéricos como `"update"`, `"fix"` o `"wip"`.
- Estructura recomendada para cada `git commit`:
  1. **Asunto claro** indicando la funcionalidad, contenido o corrección principal.
  2. **Detalle de lo agregado (`Agregado:` / cuerpo del commit)** enumerando los componentes, módulos, activos, reglas o validaciones incorporadas en ese commit.

## Arquitectura del Proyecto

- **Aprendizaje local con autoactualizador:** toda la aplicación educativa funciona sin conexión dentro de la app de escritorio (`app-ui/index.html` empaquetada con Tauri); la única conexión externa es a GitHub Releases para verificar y descargar actualizaciones firmadas con Minisign.
- **App nativa:** la interfaz vive en `app-ui/index.html` y se empaqueta con Tauri v2 (`src-tauri/`). El `.exe` de Windows se genera con GitHub Actions al subir un tag `v*`. No volver a entregar como webapp.
