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

- **100% local y sin conexión:** toda la aplicación debe funcionar de forma autónoma en `OtterHTML.html` sin servidores, sin llamadas a APIs externas y sin dependencias externas en `Cargo.toml`.
- **Sincronización con Rust:** después de modificar `OtterHTML.html`, recompila siempre con `cargo build` para validar que `include_str!("../OtterHTML.html")` en `src/main.rs` embebe la última versión sin errores ni advertencias.
