# Gate 0 — Esqueleto navegable con terminal

**Estado:** ✅ Cerrado (tag: `gate-0-esqueleto`)

**Alcance:** el *walking skeleton* que valida la decisión arquitectónica más cara de
revertir: GTK4 + VTE frente a Tauri + xterm.js. Cubre navegación de directorios, vista de
lista, sidebar de lugares, terminal integrada y sincronización bidireccional de
directorio. **Deja fuera** a propósito: operaciones de archivo (copiar, mover, papelera),
menú contextual, pestañas, vista de grilla y miniaturas.

## Prompts

| # | Prompt | Estado |
|---|--------|--------|
| 1 | [Esqueleto navegable con terminal integrada](prompts/01-esqueleto-navegable.md) | ✅ Completado |

## Resultado actual

Aplicación funcionando en Fedora 41 con GTK 4.16.13, libadwaita 1.6.10 y VTE 0.78.6.
Seis módulos, ~700 líneas de Rust más una hoja de estilos de ~200.

La decisión arquitectónica queda **validada**: el feature central del proyecto —la
sincronización de directorio entre shell y vista— son unas pocas líneas apoyadas en
`current-directory-uri` de VTE y `feed_child`, y la enumeración de directorios con
auto-refresco la resuelve `GtkDirectoryList` sin código propio. El presupuesto de
esfuerzo quedó libre para la estética, que era el objetivo.

Dos bugs aparecieron y se corrigieron dentro del gate: un panic por doble préstamo de
`RefCell` al navegar hacia atrás (con test de regresión que se comprobó revirtiendo el
arreglo) y un `Gtk-WARNING` por márgenes de CSS en los scrollbars. Ambos son la
justificación directa del smoke test que quedó como verificación de dominio: ninguno de
los dos rompía la compilación.

**Pendiente asumido al cerrar:** el `cd` hacia la terminal se envía sin comprobar que el
prompt esté libre; con un proceso en primer plano el texto va a parar dentro de él. Está
como item 🔴 1 del backlog.

**Prueba manual final:** ✅ aprobada el 2026-07-31.

**Inicio:** 2026-07-31 **Cierre:** 2026-08-01
