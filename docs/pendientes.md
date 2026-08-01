# Pendientes — backlog

Backlog plano de tareas. No hay gates predefinidos: el alcance de cada gate se decide al
abrirlo, seleccionando items de este archivo según prioridad y dependencias.

Un item corresponde exactamente a un `prompt-ejecutar.md`. **Los items completados se
eliminan**; su historia queda en la bitácora y en el prompt archivado.

## Prioridades

- 🔴 **Crítico** — necesario ahora para poder seguir desarrollando
- 🟡 **Importante** — necesario pronto
- 🟢 **A valorar** — se decide si entra en el siguiente gate
- ⚪ **En la mira** — no accionable aún, requiere contexto previo

## Backlog

| # | Prioridad | Tarea | Depende | Notas |
|---|-----------|-------|---------|-------|
| 1 | 🔴 | No mandar el `cd` a la terminal si hay un proceso en primer plano o el prompt está ocupado | — | Hoy con `vim` abierto el texto se escribe dentro del editor. Vías: `tcgetpgrp` sobre el pty y comparar con el pid de la shell, o integración OSC 133 |
| 2 | 🟡 | Operaciones de archivo: copiar, mover, renombrar, papelera | — | Todo con GIO async y diálogo de progreso. La papelera vía `g_file_trash`, no borrado real |
| 3 | 🟡 | Menú contextual sobre la lista y sobre el fondo | 2 | Abrir con…, copiar, cortar, renombrar, papelera, «abrir terminal aquí» |
| 4 | 🟡 | Persistir estado de la ventana | — | Tamaño, posición del divisor, terminal visible o no, sidebar. En `~/.config/duet/` o GSettings |
| 5 | 🟡 | Pegar rutas de la selección en la terminal | 1 | Seleccionar archivos y mandar sus rutas escapadas al prompt. Nadie lo hace bien y es lo más útil de tener las dos vistas juntas |
| 6 | 🟢 | Vista de grilla con miniaturas | — | Leer `thumbnail::path` de `GFileInfo`: el sistema ya las generó, no hay que generarlas |
| 7 | 🟢 | Pestañas con `AdwTabView` | 4 | Una terminal por pestaña, no una global: si cada pestaña es un directorio, la terminal es parte de su contexto |
| 8 | 🟢 | Barra de ruta como breadcrumb navegable | — | Hoy es un subtítulo de texto. Cada segmento debería ser clicable |
| 9 | 🟢 | Búsqueda dentro del directorio actual | — | Filtro incremental sobre el `FilterListModel` que ya existe; escribir empieza a filtrar |
| 10 | 🟢 | Atajo para abrir la terminal en el directorio seleccionado | 1 | Distinto de la terminal integrada: útil cuando querés una shell aparte |
| 11 | ⚪ | Iconografía monocroma propia para carpetas | — | Es la decisión que más cambia la percepción de «elegante». Requiere decidir el set de iconos |
| 12 | ⚪ | Empaquetado: `.desktop`, icono, build release | — | Para usarla como app de verdad desde el menú de GNOME |
| 13 | ⚪ | Deshacer de operaciones de archivo | 2 | Requiere que las operaciones estén hechas primero |
