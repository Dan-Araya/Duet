# Duet

## Proyecto

Duet es un gestor de archivos para Linux con **terminal integrada de verdad**: la vista de
archivos y la shell comparten directorio en ambos sentidos. Nace de una carencia concreta —
Nautilus tiene la estética pero renunció a la terminal; Dolphin tiene la terminal con una
estética que envejeció. Duet apunta a lo oscuro, minimalista y limpio, con la terminal como
ciudadana de primera clase.

**Stack: GTK4 + libadwaita + VTE, en Rust.** Se eligió sobre Tauri por dos razones que no
conviene relitigar:

1. **VTE es un widget nativo.** Es el emulador que usan GNOME Terminal y Ptyxis, y expone el
   directorio de la shell (OSC 7) como propiedad. El feature central del proyecto sale casi
   gratis; en Tauri habría que montar `portable-pty` + xterm.js y resolver el puente IPC.
2. **GIO/GVfs regala la plomería.** Enumeración asíncrona e incremental, auto-actualización
   ante cambios en disco, papelera freedesktop, miniaturas ya generadas por el sistema, tipos
   MIME. Reimplementar eso a mano es donde mueren los gestores de archivos caseros.

Lo que se aceptó a cambio: el layout lo deciden los widgets de GTK, no nosotros. Si en algún
momento la visión estética depende de animaciones o layouts que GTK no puede expresar, esa es
la señal para reabrir la decisión — y solo entonces.

## Arquitectura (resumen)

Cadena de datos, toda perezosa (un directorio de 100k entradas no materializa 100k widgets):

```
DirectoryList  → FilterListModel → SortListModel  → MultiSelection → ColumnView
(GIO, async,      (ocultos)         (dirs primero    (selección)      (virtualizado)
 auto-refresca)                      + columna)
```

| Módulo | Responsabilidad |
|---|---|
| `src/dir_model.rs` | La cadena de modelos y el estado de navegación (`Navigator`): dónde estamos, historial atrás/adelante, filtro de ocultos. |
| `src/file_view.rs` | `ColumnView`, factories de celda y sorters por columna. |
| `src/terminal.rs` | VTE: spawn de la shell, paleta, `cd` con comillado POSIX, y el puente OSC 7. |
| `src/sidebar.rs` | Lugares del usuario; su selección sigue a la navegación. |
| `src/window.rs` | Ensambla todo y resuelve la sincronización bidireccional. |
| `src/style.rs` | Carga del CSS y recarga en caliente vía `GFileMonitor`. |

**Invariantes:**

- `Navigator` es la única fuente de verdad sobre el directorio actual. La terminal y la vista
  son ambos observadores suyos; nunca se hablan entre sí directamente.
- La sincronización usa un flag `syncing` para cortar el eco: cuando la terminal manda, no se
  le devuelve un `cd`.
- **Cualquier método que mute estado y después notifique listeners debe soltar sus préstamos
  de `RefCell` antes de notificar.** Los listeners consultan el estado. Ignorar esto ya causó
  un panic en `go_back()`; hay un test de regresión que lo cubre.

## Restricciones del proyecto

Numeradas porque `guardi-arquitectura` las verifica en cada cierre de gate.

1. **Nada bloqueante en el hilo de UI.** Toda operación de archivo pasa por las APIs async de
   GIO. Prohibido `std::fs` bloqueante dentro de callbacks de widgets o señales.
   *Verificación:* `grep -nE 'std::fs::(read|write|copy|remove|create)' src/` sobre el diff.
   Excepción: los fixtures dentro de `#[cfg(test)]`, que no corren en el hilo de UI.
   Cualquier otra aparición debe estar justificada en la bitácora.

2. **La estética vive solo en el CSS.** Nada de colores, radios ni espaciados codificados en
   Rust. Única excepción: la paleta ANSI de VTE, porque su API no toma CSS — está aislada en
   `src/terminal.rs` y marcada como tal.
   *Verificación:* `grep -nE '#[0-9a-fA-F]{6}|RGBA::new' src/` no devuelve nada fuera de
   `src/terminal.rs`.

3. **Plataforma objetivo: Wayland + GNOME.** Sin dependencias fuera de GTK4, libadwaita, VTE
   y la stdlib. Cada crate nuevo se justifica en la bitácora antes de entrar.
   *Verificación:* diff de `Cargo.toml`; toda alta trae su párrafo en `docs/bitacora.md`.

4. **Todo bug corregido trae test de regresión.** El test debe fallar sin el arreglo — hay que
   comprobarlo revirtiendo el fix, no suponerlo.
   *Verificación:* si el diff arregla un bug de lógica y no suma test, es ❌.

## Flujo de trabajo

### El ciclo por tarea

```
Escribís prompt-ejecutar.md   → una tarea de un gate; rama desde develop (obligatorio)
       ▼
Executor (modelo pesado)      → codea, corre scripts/test.sh
       │                         NO documenta, NO commitea, NO pushea
       │                         deja git diff + logs/ como evidencia
       ▼
guardi-docs (modelo ligero)   → lee diff + logs + prompt-ejecutar.md
       │                         archiva en docs/gates/, actualiza bitácora y estado
       │                         ELIMINA prompt-ejecutar.md, commit + push a develop
       ▼
Probás a mano                 → falla: nuevo prompt-ejecutar.md · pasa: siguiente tarea
       ▼
Gate completo                 → guardi-arquitectura + guardi-convencion
                              → solo con ✅ de AMBOS: tag gate-N-nombre + merge a main
```

**Granularidad:** un `prompt-ejecutar.md` por tarea atómica, no por gate. Si dos cambios son
inseparables (una feature y su test), es un solo prompt.

### Ramas y commits

- `main` — solo recibe merges de `develop` cuando un gate cierra con ✅.
- `develop` — integración; recibe los pushes de `guardi-docs`.
- Rama por tarea, **siempre**: `gate-N-descripcion` o `fix-descripcion`.
- Tag por gate: `gate-N-nombre`, sobre el commit de merge en `main`.
- Commits atómicos, mensaje `gate-N: descripción de la tarea`.

### Verificaciones

Un solo comando: **`scripts/test.sh`**. Corre build, tests, clippy y el smoke test, e imprime
PASS/FAIL por bloque.

| Bloque | Comando | Qué protege |
|---|---|---|
| build | `cargo check --all-targets` | Que compile, tests incluidos |
| tests | `cargo test` | Lógica del `Navigator` y regresiones |
| lint | `cargo clippy --all-targets -- -D warnings` | Que los avisos no se acumulen |
| smoke | `scripts/smoke.sh` | Arranque real: sin panics, sin `Gtk-WARNING`, sin `CRITICAL` |

El smoke test es la verificación de dominio: **detecta lo que los tests unitarios no ven**,
porque los errores de GTK aparecen en runtime como mensajes en stderr, no como fallos de
compilación ni excepciones. Habría atrapado los dos bugs del Gate 0 (el `Gtk-WARNING` del
slider por márgenes de CSS, y el panic de `RefCell` al ir atrás).

Necesita una sesión gráfica. Sin display disponible reporta **SKIP**, nunca PASS — un pase
falso es peor que no correrlo.

### Plantilla de `prompt-ejecutar.md`

```markdown
# Gate N — Prompt M: título

## Objetivo
(una línea)

## Comportamiento esperado
(comportamiento observable: entradas, salidas, efectos visibles, casos borde)

## Restricciones
(qué no se toca; requisitos de plataforma)

## Riesgos a verificar
(qué podría romperse de forma no obvia y cómo comprobarlo)

## Pistas de código (opcional, no vinculante)
(ubicaciones, nombres existentes, constantes)

## Verificaciones esperadas
(comandos a correr y resultado esperado)
```

Al escribirlo: especificá **comportamiento observable**, dejá claro que las pistas de código
no son vinculantes, e incluí siempre qué **no** se toca — es la sección que más regresiones
evita.

## Guardianes y agentes

| Agente | Cuándo se activa | Qué hace |
|---|---|---|
| `guardi-docs` | Después de cada prompt ejecutado | Archiva el prompt, actualiza bitácora/estado/pendientes, borra `prompt-ejecutar.md`, commit + push a `develop` |
| `guardi-arquitectura` | Antes de cerrar un gate | Verifica las cuatro restricciones. Solo lectura |
| `guardi-convencion` | Antes de cerrar un gate | Verifica que la documentación esté completa y no se contradiga. Solo lectura |

Definiciones en `.claude/agents/` con espejo en `.opencode/agents/`. **Si tocás uno, tocá el
otro**: desincronizarlos es un anti-patrón explícito de la metodología.

La referencia completa está en [`metodologia-gates.md`](metodologia-gates.md).
