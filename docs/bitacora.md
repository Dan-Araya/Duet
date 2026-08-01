# Bitácora

Registro cronológico por sesión de trabajo. Para el detalle técnico de cada gate, ver su
README en `docs/gates/`.

Este es el único lugar donde queda **por qué** se decidió algo. El código dice qué hace;
el README del gate dice qué se construyó; la bitácora dice por qué se eligió ese camino y
qué se descartó.

## Índice

- [2026-07-31 — Elección de stack y esqueleto navegable](#2026-07-31--elección-de-stack-y-esqueleto-navegable)
- [2026-08-01 — Bootstrap de la metodología de gates](#2026-08-01--bootstrap-de-la-metodología-de-gates)

---

## 2026-07-31 — Elección de stack y esqueleto navegable

**Qué se hizo**: se eligió el stack del proyecto tras comparar GTK4+Rust contra
Tauri+Rust, y se construyó el esqueleto completo: navegación, vista de lista, sidebar,
terminal integrada y sincronización de directorio en ambos sentidos. Ver
[Gate 0](gates/gate-0-esqueleto/README.md).

**Qué se decidió**:

- **GTK4 + libadwaita + VTE en Rust, por encima de Tauri + xterm.js.** El atractivo de
  Tauri era la libertad estética total del CSS web. Se descartó al separar dos cosas que
  se confundían: GTK4 **también** tiene CSS (colores, radios, sombras, tipografía,
  transiciones, recarga en caliente), y lo que no da es **layout** libre —no hay flexbox
  ni grid, el layout lo deciden los widgets. El criterio que zanjó la discusión: si la
  visión estética se describe en términos de color, espaciado, tipografía e iconografía,
  GTK alcanza; si depende de movimiento y layouts inventados, no. La de Duet es lo
  primero. A favor de GTK pesaron además VTE como widget nativo y GIO/GVfs resolviendo la
  plomería de archivos. En contra de Tauri en Linux: WebKitGTK como único webview
  (rendimiento inconsistente, bug de DMA-BUF con NVIDIA) y el drag & drop saliente, que
  es un problema conocido y mal resuelto en webviews.
- **Slint quedó como plan C**, no como plan A: da libertad estética sin webview, pero
  obligaría a dibujar la terminal sobre un parser propio, que es trabajo serio.
- **Rust sobre Python** para el mismo stack: el prototipo habría salido en un tercio del
  tiempo con PyGObject, pero el proyecto se piensa a largo plazo y `gtk4-rs` envejece
  mejor. El cuello de botella real es GTK en ambos casos.
- **La API deprecada de VTE se usa a propósito.** VTE 0.78 deprecó `current-directory-uri`
  en favor de los termprops (`vte.cwd`), pero los bindings de `vte4` 0.10 no exponen el
  getter de termprops tipo URI. Migrar hoy significaría FFI crudo sin ganancia, así que la
  llamada quedó aislada en una sola función para que el cambio futuro sea trivial.
- **Se quitó la dependencia `notify`** al descubrir que `GFileMonitor` de GIO vigila el
  CSS igual de bien, sin threads y sin dependencia extra. Primera aplicación de la
  restricción 3 antes de que existiera como restricción.

**Artefactos**: [prompt](gates/gate-0-esqueleto/prompts/01-esqueleto-navegable.md) ·
[README del gate](gates/gate-0-esqueleto/README.md)

---

## 2026-08-01 — Bootstrap de la metodología de gates

**Qué se hizo**: se instaló la metodología de `metodologia-gates.md` en el repositorio
(CLAUDE.md, los tres guardianes con su espejo en `.opencode/`, `scripts/test.sh`, los
documentos vivos), se creó el repositorio remoto con las ramas `main` y `develop`, y se
archivó retroactivamente el Gate 0.

**Qué se decidió**:

- **La verificación de dominio es un smoke test de arranque real**, no un snapshot
  visual. Razón: los dos bugs del Gate 0 —el `Gtk-WARNING` de los scrollbars y el panic al
  ir atrás— no rompían la compilación ni fallaban ningún test; el primero solo aparecía
  como texto en stderr y el segundo mataba el proceso. `scripts/smoke.sh` lanza la app,
  espera, y falla si encuentra un panic o un diagnóstico de GTK/GLib. Se descartó el
  snapshot visual porque la estética cambia a diario y daría falsos positivos constantes.
- **El smoke test reporta SKIP sin sesión gráfica, nunca PASS.** Un pase falso es peor que
  no correr la verificación.
- **Se documentó el Gate 0 retroactivamente** en vez de empezar limpio desde el Gate 1,
  para no perder el registro de por qué se eligió GTK sobre Tauri: es exactamente el tipo
  de decisión que se relitiga cada dos semanas si no está escrita.
- **Cuarta restricción con matiz**: «todo bug corregido trae test de regresión» exige que
  el test se compruebe **revirtiendo el arreglo**, no suponiendo que falla. Se aplicó ya
  con el panic de `go_back()`: al restaurar el `borrow_mut()` original, el test falló
  señalando `dir_model.rs:161`, que es la línea de `can_go_back()`.
- **Se añadió una sexta comprobación al guardián de arquitectura**, fuera de las cuatro
  restricciones formales: ningún método de `Navigator` puede mantener un préstamo de
  `RefCell` vivo mientras notifica a los listeners. Es un invariante que ya se violó una
  vez y que no se detecta leyendo el método aislado.

**Artefactos**: [CLAUDE.md](../CLAUDE.md) · [estado de gates](gates/estado.md) ·
[backlog](pendientes.md)
