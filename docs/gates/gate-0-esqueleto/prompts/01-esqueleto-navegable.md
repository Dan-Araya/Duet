# Gate 0 — Prompt 1: esqueleto navegable con terminal integrada

## Prompt original

> Este prompt no existió como archivo: el Gate 0 se ejecutó en conversación, antes de
> adoptar la metodología. Se reconstruye aquí a partir del diff y de lo acordado, para
> que el gate quede archivado como cualquier otro. Los gates siguientes sí parten de un
> `prompt-ejecutar.md` real.

## Objetivo

Validar la decisión arquitectónica más cara de revertir (GTK4 + VTE frente a Tauri +
xterm.js) con un *walking skeleton*: una ventana con la lista de un directorio y una
terminal abajo que se sincronizan en ambos sentidos.

## Comportamiento esperado

- Ventana oscura con lista de archivos del directorio actual, sidebar de lugares y
  terminal integrada en un panel inferior redimensionable.
- Doble clic o Enter: entra al directorio o abre el archivo con la app por defecto.
- Navegación atrás / adelante / arriba, con los botones deshabilitados cuando no aplican.
- La terminal arranca en el directorio mostrado; hacer `cd` en ella mueve la vista, y
  navegar en la vista manda un `cd` a la terminal.
- La hoja de estilos se recarga al guardarla, sin recompilar.

## Restricciones

- Solo GTK4, libadwaita, VTE y la stdlib.
- Sin operaciones de archivo destructivas: el gate es de navegación, no de gestión.

## Resultado obtenido

Implementado y funcionando. Seis módulos (`dir_model`, `file_view`, `terminal`,
`sidebar`, `window`, `style`), unas 700 líneas.

**Lo que quedó como se esperaba:**

- Cadena `DirectoryList → FilterListModel → SortListModel → MultiSelection` alimentando
  un `ColumnView` virtualizado, con columnas ordenables y directorios siempre primero
  (un `MultiSorter` compone: dirs primero → criterio de columna → nombre como desempate).
- Sincronización bidireccional real: OSC 7 para terminal → vista, `feed_child` con
  comillado POSIX para vista → terminal, y un flag `syncing` que corta el eco.
- Recarga en caliente del CSS con `GFileMonitor` — verificada en vivo: editar
  `resources/style.css` con la app abierta la repinta y deja `· style.css recargado` en
  el log.
- Sidebar de lugares cuya selección sigue a la navegación venga de donde venga.

**Lo que se intentó y se descartó:**

- **Migrar a la API de termprops de VTE 0.78.** `current-directory-uri` está deprecada
  desde esa versión en favor de la propiedad `vte.cwd`. Se descartó al comprobar que los
  bindings de `vte4` 0.10 no generan el getter de termprops de tipo URI:
  `vte_terminal_ref_termprop_uri` está comentado en `src/auto/terminal.rs`. Usar la API
  nueva exigiría FFI crudo sin ganar nada hoy. La vieja quedó aislada en
  `terminal::connect_cwd_changed` para que migrar sea cambiar una función.
- **La dependencia `notify`** para vigilar el CSS: se agregó y se quitó al ver que
  `GFileMonitor` de GIO hace lo mismo sin threads y sin dependencia extra.
- **Captura de pantalla automática** para revisar la estética: GNOME bloquea
  `org.gnome.Shell.Screenshot` por D-Bus y el intento por XWayland tampoco prosperó. La
  revisión visual quedó como prueba manual.

**Bugs encontrados y corregidos dentro del gate:**

1. **Panic al pulsar «atrás».** `go_back()` mantenía vivo un `borrow_mut()` del historial
   durante todo el bloque `if let`; adentro, `set_dir` notificaba a los listeners y uno
   de ellos llamaba `can_go_back()`, que hace `borrow()` sobre el mismo `RefCell` → doble
   préstamo → panic y proceso muerto. Corregido extrayendo el `pop()` a un `let` previo,
   en `go_back` y `go_forward`.
2. **`Gtk-WARNING` de tamaños negativos** en los sliders de scrollbar: la regla CSS
   declaraba `min-width` sin `margin`, y Adwaita usa el margen para calcular el tamaño
   mínimo, con lo que GTK pedía anchos de −6px.

**Pendiente conocido y asumido:** el `cd` hacia la terminal se manda siempre, sin
comprobar que el prompt esté libre. Con un proceso en primer plano (por ejemplo `vim`),
el texto se escribe dentro de ese proceso. Es el item 1 del backlog.

## Verificaciones

- `cargo build`: ✅
- `cargo test`: ✅ 1 test (`navegar_con_listeners_que_consultan_el_historial`)
- **Regresión comprobada revirtiendo el fix**: ✅ — con el `borrow_mut()` original, el
  test falla con `panicked at src/dir_model.rs:161` (la línea de `can_go_back`), que es
  exactamente la causa diagnosticada. Restaurado el arreglo, pasa.
- Arranque sin diagnósticos tras corregir el CSS: ✅ (log sin `Gtk-WARNING`)
- Prueba manual: ✅ aprobada el 2026-07-31 — «está espectacular». Con dos observaciones
  que se atendieron en el acto: terminal más pequeña por defecto (`paned.set_position`
  de 450 a 560) y el cierre al ir atrás, que resultó ser el panic descrito arriba.
