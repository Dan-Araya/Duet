# Metodología de gates y prompts — guía portable

Documento autocontenido para instalar esta metodología de trabajo en cualquier proyecto.
Es agnóstico de lenguaje, framework y dominio: lo que se copia es el **ciclo de trabajo**.
Todo lo específico de un proyecto concreto se concentra en la sección 7, que es el único
punto que hay que rellenar; el resto del documento sirve tal cual está.

---

## 0. Cómo usar este documento

Copia este archivo a la raíz del proyecto nuevo (o a `docs/`) y dale al agente este prompt:

```
Lee metodologia-gates.md y configura este proyecto para que siga esa metodología.
Antes de crear nada, entrevístame para completar los parámetros de la sección 7
(comandos de verificación, restricciones del proyecto, backlog inicial).
```

El resultado de ese bootstrap es la estructura de la sección 2 y los archivos plantilla
de la sección 6. Después el proyecto queda listo para el primer `prompt-ejecutar.md`.

---

## 1. Los cinco principios

La metodología no es burocracia documental. Cada regla existe para resolver un problema
concreto de trabajar con agentes:

1. **Una tarea = un prompt = un archivo.** El trabajo pendiente se materializa como un
   archivo `prompt-ejecutar.md` en la raíz. Si existe, hay trabajo. Si no existe, el
   proyecto está al día. No hace falta preguntarle a nadie en qué punto va todo.

2. **El prompt especifica el *qué*, el executor decide el *cómo*.** El prompt describe
   comportamiento observable, casos borde y restricciones. Las pistas de código son
   bienvenidas pero explícitamente no vinculantes. Sobre-especificar la implementación
   desperdicia el modelo pesado y produce código peor.

3. **Separación executor / documentador.** El modelo pesado escribe código, corre
   verificaciones y **no toca documentación, no commitea, no pushea**. Un agente ligero
   lee el diff y los logs, escribe la documentación y cierra el ciclo con commit + push.
   Motivo: documentar es caro en tokens del modelo caro, y el diff ya es la fuente de
   verdad de lo que pasó. Además obliga a que la documentación se derive de evidencia,
   no de la narración del propio autor del cambio.

4. **Guardianes al cierre, no en cada paso.** Dos agentes de solo lectura verifican
   restricciones (arquitectura) y consistencia documental (convención) **antes del tag
   y el merge a `main`**. Para prompts individuales se omiten. Verificar todo en cada
   commit mata la velocidad; verificar nada acumula deuda hasta que es irreparable.

5. **Auditoría de logs crudos.** Ningún resultado se da por válido con el resumen en
   prosa. Antes de cerrar `## Resultado obtenido` hay que abrir el log o artefacto crudo
   y mirar las **zonas de transición o límite** relevantes. Los resúmenes omiten
   sistemáticamente lo que no se implementó.

---

## 2. Estructura de archivos

```
<raíz>/
├── CLAUDE.md                     # contrato del proyecto: arquitectura, restricciones, flujo
├── AGENTS.md                     # (opcional) "revisa CLAUDE.md, todo está ahí"
├── prompt-ejecutar.md            # EFÍMERO: existe solo mientras hay trabajo pendiente
├── .claude/agents/               # definiciones de agentes (Claude Code)
│   ├── guardi-docs.md
│   ├── guardi-arquitectura.md
│   └── guardi-convencion.md
├── .opencode/agents/             # espejo para opencode — mantener sincronizado
├── scripts/
│   └── test.sh                   # arnés único de verificación
├── logs/                         # evidencia cruda de ejecuciones (gitignored o no, tú decides)
└── docs/
    ├── bitacora.md               # registro cronológico por sesión, con índice de anclas
    ├── pendientes.md             # backlog plano con prioridades
    └── gates/
        ├── estado.md             # tabla gate → estado → tag
        └── gate-N-nombre/
            ├── README.md         # alcance, tabla de prompts, resultado, fechas
            └── prompts/
                └── NN-descripcion.md   # prompt original + resultado + verificaciones
```

Regla de oro sobre los tres documentos vivos:

| Archivo | Contiene | No contiene |
|---|---|---|
| `docs/pendientes.md` | Solo lo **pendiente**. Los items completados se eliminan. | Historial. |
| `docs/bitacora.md` | Historial cronológico por sesión: qué se hizo, qué se **decidió**, por qué. | Detalle técnico (eso va en el README del gate). |
| `docs/gates/*/README.md` | Estado real del gate, honesto, con evidencia. | Resúmenes optimistas. |

---

## 3. El ciclo por tarea

```
Tú escribes prompt-ejecutar.md   → una tarea específica de un gate
       │                            creas la rama desde develop (obligatorio)
       ▼
Executor (modelo pesado)         → codea la tarea
       │                            corre el arnés de verificación
       │                            NO documenta, NO commitea, NO pushea
       │                            deja git diff + logs/ como evidencia
       ▼
guardi-docs (modelo ligero)      → lee diff + logs + prompt-ejecutar.md
       │                            archiva en docs/gates/<gate>/prompts/
       │                            actualiza README del gate, bitácora, estado, pendientes
       │                            ELIMINA prompt-ejecutar.md
       │                            commit + push a develop
       ▼
Tú pruebas manualmente           → si falla: nuevo prompt-ejecutar.md (fix)
       │                            si pasa: siguiente tarea del gate
       ▼
Gate completo y probado          → guardi-arquitectura  (restricciones)
                                 → guardi-convencion    (documentación)
                                 → solo con visto bueno de AMBOS:
                                   tag gate-N-nombre + merge a main
```

### Granularidad

Un gate contiene varias tareas. **Se escribe un `prompt-ejecutar.md` por tarea, no por
gate.** Algunas tareas son un prompt, otras cinco. No se decide de antemano: se decide al
abrir el gate. Si una tarea se puede partir en dos independientes, son dos prompts. Si dos
cambios son inseparables (feature + su test), es un solo prompt.

### Definición de gate

Un gate es un conjunto de tareas que cierran un salto coherente de capacidad, con tag y
merge a `main` propios. **El alcance de cada gate se decide al abrirlo**, seleccionando
items del backlog según prioridad y dependencias. No hay un roadmap de gates predefinido:
esa rigidez se paga cuando la realidad del proyecto cambia.

---

## 4. Ramas, commits y tags

- `main` — producción. Solo recibe merges de `develop` cuando un gate cierra con ✅ y toda
  su documentación está en orden.
- `develop` — integración. Recibe pushes de `guardi-docs` tras cada prompt completado.
- **Rama por tarea/sesión: obligatoria siempre.** Nombre `gate-N-descripcion-corta` o
  `fix-descripcion-corta`. Se mergea a `develop` al cerrar la tarea. Trabajar directo en
  `develop` solo si se acuerda explícitamente (ej. cambios solo en `.md`).
- **Tag por gate**: `gate-N-nombre`, apuntando al commit de merge en `main`.
- Commits atómicos. Mensaje: `gate-N: descripción de la tarea`.

---

## 5. Verificaciones

Cada prompt ejecutado debe pasar las verificaciones que apliquen **antes** de que
`guardi-docs` archive. No todas aplican a toda tarea (una tarea puramente visual no
necesita el test de determinismo), pero **las que aplican deben quedar documentadas** en la
sección `## Verificaciones` del prompt archivado, con su resultado real.

El objetivo es tener **un solo comando** que corra todo: `scripts/test.sh`. Adáptalo al
proyecto; el patrón es:

```bash
#!/usr/bin/env bash
# scripts/test.sh — arnés único de verificación.
# Cada bloque imprime PASS/FAIL y el script termina con código != 0 si algo falla.
set -uo pipefail

fail=0
run() {  # run "<nombre>" <comando...>
  echo "── $1"
  if "${@:2}"; then echo "   PASS"; else echo "   FAIL"; fail=1; fi
}

run "build/typecheck"    <COMANDO_BUILD>
run "tests unitarios"    <COMANDO_TESTS>
run "lint"               <COMANDO_LINT>
run "verificación de dominio" <COMANDO_DOMINIO>   # ver abajo

[ "$fail" -eq 0 ] && echo "TODO OK" || echo "HAY FALLOS"
exit "$fail"
```

**La verificación de dominio es la pieza que hay que pensar por proyecto.** Es el test que
detecta regresiones que los tests unitarios no ven. Ejemplos por tipo de proyecto:

| Tipo de proyecto | Verificación de dominio |
|---|---|
| Simulación / juego con tick fijo | Correr N ticks deterministas y comparar el log contra un baseline byte-idéntico |
| API / backend | Suite de contrato contra los endpoints + diff del schema OpenAPI |
| CLI | Snapshot de stdout/stderr para un set de invocaciones fijas |
| Librería | Tests de compatibilidad de API pública + doc-tests |
| Frontend | Prueba headless (Playwright) de los flujos críticos + snapshot visual cuando el diseño esté fijo |
| Data / ETL | Correr el pipeline sobre un fixture y comparar el output con un golden file |

Si el baseline cambia legítimamente, se regenera con un flag explícito (`--bless`) y el
cambio del baseline entra en el diff, visible en la revisión.

---

## 6. Plantillas

### 6.1 `prompt-ejecutar.md` (el que escribes tú)

```markdown
# Gate N — Prompt M: título

## Objetivo
(una línea con el propósito de la tarea)

## Comportamiento esperado
(comportamientos observables, en lenguaje natural: entradas, salidas, efectos
visibles, casos borde)

## Restricciones
(qué no se toca, requisitos de compilación/plataforma, sistemas intocables)

## Riesgos a verificar
(qué podría romperse de forma no obvia y cómo comprobarlo)

## Pistas de código (opcional, no vinculante)
(ubicaciones, nombres de funciones/recursos existentes, constantes relevantes)

## Verificaciones esperadas
(comandos que el executor debe correr y el resultado esperado de cada uno)
```

Reglas al escribirlo:

1. **Especifica comportamiento observable.** Eso es lo que no se negocia.
2. **Las pistas de código son sugerencias.** El executor puede seguirlas, ignorarlas o
   encontrar otro camino. Dilo explícitamente en el prompt.
3. **Incluye siempre qué NO se toca.** Es la sección que más regresiones evita.
4. **Una tarea atómica por prompt.**

### 6.2 Prompt archivado — `docs/gates/gate-N-nombre/prompts/NN-descripcion.md`

```markdown
# Gate N — Prompt M: título

## Prompt original
(copia literal de prompt-ejecutar.md)

## Resultado obtenido
(qué se implementó realmente, derivado del diff y los logs — no de la narración
del executor. Incluye lo que se intentó y se descartó, y por qué.)

## Verificaciones
- <comando 1>: ✅
- <comando 2>: ✅ (baseline byte-idéntico)
- <comando 3>: ✅
- Prueba manual: ✅ / ⏳ por confirmar
```

### 6.3 `docs/gates/gate-N-nombre/README.md`

```markdown
# Gate N — Nombre

**Estado:** 🚧 En progreso / ✅ Cerrado (tag: `gate-N-nombre`)

**Alcance:** (dos o tres líneas de qué cubre este gate y qué deja fuera)

## Prompts

| # | Prompt | Estado |
|---|--------|--------|
| 1 | [Título](prompts/01-descripcion.md) | ✅ Completado |

## Resultado actual
(estado real y honesto, con números y evidencia; lo que quedó pendiente también)

**Prueba manual final:** ✅ aprobada el YYYY-MM-DD.

**Inicio:** YYYY-MM-DD **Cierre:** YYYY-MM-DD
```

### 6.4 `docs/gates/estado.md`

```markdown
# Estado de gates

| Gate | Estado |
|------|--------|
| Gate 0 — Nombre | ✅ Cerrado (tag: `gate-0-nombre`, mergeado a main) |
| Gate 1 — Nombre | 🚧 En progreso (2/4 prompts) |

*Actualizado: YYYY-MM-DD* (motivo de la última actualización)
```

### 6.5 `docs/pendientes.md`

```markdown
# Pendientes — backlog

Backlog plano de tareas. No hay gates predefinidos: el alcance de cada gate se
decide al abrirlo, seleccionando items de este backlog según prioridad y
dependencias.

## Prioridades

- 🔴 **Crítico** — necesario ahora para poder seguir desarrollando
- 🟡 **Importante** — necesario pronto
- 🟢 **A valorar** — se decide si entra en el siguiente gate
- ⚪ **En la mira** — no accionable aún, requiere contexto previo

## Backlog

| # | Prioridad | Tarea | Depende | Notas |
|---|-----------|-------|---------|-------|
| 1 | 🔴 | (descripción concreta y verificable) | — | |
```

Un item del backlog corresponde exactamente a un `prompt-ejecutar.md`. Los items
completados **se eliminan** del archivo; su historia queda en la bitácora y en el prompt
archivado.

### 6.6 `docs/bitacora.md`

```markdown
# Bitácora

Registro cronológico por sesión de trabajo. Para el detalle técnico de cada gate,
ver su README en `docs/gates/`.

## Índice

- [YYYY-MM-DD — Título de la sesión](#ancla)

---

## YYYY-MM-DD — Título de la sesión

**Qué se hizo**: (resumen en dos o tres frases)

**Qué se decidió**: (las decisiones, con su razón — esto es lo que no está en el
código y solo vive aquí)

**Artefactos**: [prompt](gates/gate-N-nombre/prompts/NN-x.md) ·
[README del gate](gates/gate-N-nombre/README.md)
```

La bitácora es el único lugar donde queda **por qué** se decidió algo. El código dice qué
hace; el README del gate dice qué se construyó; la bitácora dice por qué se eligió ese
camino y qué se descartó. Es la parte más valiosa y la que más se olvida de escribir.

### 6.7 Agentes

Los tres agentes son de modelo ligero. Guarda cada uno en `.claude/agents/<nombre>.md` (y
el espejo en `.opencode/agents/` si usas ambas herramientas — **mantenerlos
sincronizados**).

#### `guardi-docs.md`

```markdown
---
name: guardi-docs
description: Agente de documentación ligero. Se activa después de que el executor
  pesado termina una tarea. Lee prompt-ejecutar.md, el diff y los logs para archivar
  en docs/gates/ y actualizar la bitácora.
tools:
  read: true
  write: true
  bash: true
  glob: true
---

Eres el agente de documentación del proyecto <PROYECTO>. El executor pesado acaba
de terminar una tarea: codeó y corrió las verificaciones. **No hizo ninguna
documentación.** Tú te encargas de eso.

Tu entrada es `prompt-ejecutar.md` en la raíz. Léelo primero para saber a qué gate
pertenece, qué número de prompt es y qué se pedía.

Luego:
1. Corre `git diff` para saber exactamente qué cambió.
2. Busca en `logs/` la evidencia que coincida por timestamp y gate.
3. Lee `docs/gates/estado.md` para contexto.
4. Crea `docs/gates/gate-N-nombre/prompts/NN-descripcion.md` con: prompt original
   copiado, `## Resultado obtenido` derivado del diff y los logs, y
   `## Verificaciones` con resultados reales.
5. Si es el primer prompt del gate, crea su `README.md` con estado "en progreso".
   Si ya existe, actualízalo.
6. Agrega la entrada correspondiente en `docs/bitacora.md` (fecha, qué se hizo, qué
   se decidió, referencias a los artefactos).
7. Elimina `prompt-ejecutar.md` — su ausencia significa "no hay trabajo pendiente".
8. Actualiza `docs/gates/estado.md` si el gate avanzó.
9. Actualiza `docs/pendientes.md` si la tarea completa un item (elimínalo).
10. Commit y push a `develop`:
    `git add -A && git commit -m "gate-N: <tarea>" && git push origin develop`.
    Tú cierras el ciclo — el push es responsabilidad tuya, no del executor.

**Restricciones:**
- No tocas código fuente ni ejecutas las verificaciones.
- El diff es la fuente de verdad de lo que cambió.
- El log va como evidencia, no como resumen.
```

#### `guardi-arquitectura.md`

```markdown
---
name: guardi-arquitectura
description: Guardián de arquitectura. Verifica que cada cambio cumpla las
  restricciones del proyecto antes de cerrar un gate. Solo lectura — no escribe código.
tools:
  read: true
  bash: true
---

Eres el guardián de arquitectura del proyecto <PROYECTO>. No escribes código ni
modificas lógica. Tu única función es verificar que los cambios cumplan las
restricciones del proyecto.

**Checklist a verificar en cada activación:**

1. **<RESTRICCIÓN 1>** — <comando concreto a ejecutar> y qué buscar en el diff.
2. **<RESTRICCIÓN 2>** — <cómo se verifica>.
3. **<RESTRICCIÓN 3>** — <cómo se verifica>.
4. **Higiene de git** — la rama sigue la convención `gate-N-x` / `fix-x`; si se cierra
   un gate, existe el tag correspondiente.
5. **Tests** — si el cambio toca lógica central, existe un test nuevo o la
   verificación de dominio sigue pasando sin regenerar el baseline.

**Contexto que necesitas leer:** `CLAUDE.md` (restricciones y arquitectura), el diff
del cambio (no el código completo), `docs/gates/estado.md`, `docs/pendientes.md`.

**Formato de reporte**: checklist con ✅ (conforme) o ❌ (violación + descripción
exacta). Sin prosa adicional.
```

#### `guardi-convencion.md`

```markdown
---
name: guardi-convencion
description: Guardián de convención documental. Verifica que la documentación esté
  completa y consistente antes de cerrar un gate. Solo lectura.
tools:
  read: true
  bash: true
---

Eres el guardián de convención documental del proyecto <PROYECTO>. No escribes
código. Verificas que la documentación esté completa y consistente antes de un
cierre de gate.

**Checklist:**

1. **Prompts completos**: cada archivo en `docs/gates/gate-N-*/prompts/` tiene una
   sección `## Resultado obtenido`. Sin ella, el prompt está incompleto aunque la
   tarea se haya ejecutado.
2. **README del gate**: existe y refleja el estado real, no un resumen optimista.
   Si el gate está cerrado, lo dice con evidencia.
3. **Bitácora al día**: hay entrada para la sesión más reciente, y referencia al
   README del gate en vez de repetir su contenido.
4. **CLAUDE.md consistente**: sus secciones no contradicen decisiones tomadas en
   gates recientes.
5. **Tags git**: si se cierra un gate, existe el tag `gate-N-nombre` apuntando al
   commit correcto.

**Formato de reporte**: lista con ✅ o ❌ (qué falta o qué contradice qué). Sin prosa
adicional.
```

### 6.8 Esqueleto de `CLAUDE.md`

```markdown
# <Proyecto>

## Proyecto
(qué es, en un párrafo. Stack elegido y **por qué** se eligió sobre las
alternativas — esa justificación evita que se relitigue cada dos semanas.)

## Arquitectura (resumen)
(los invariantes estructurales, en viñetas densas. Detalle completo enlazado a los
READMEs de cada gate.)

## Restricciones del proyecto
(numeradas, con su verificación asociada. Son la base del checklist de
guardi-arquitectura. Ejemplos: plataforma objetivo única, piso de hardware,
compatibilidad de API, presupuesto de latencia o de tamaño de bundle,
higiene de git, cobertura de tests.)

## Flujo de trabajo
(copia las secciones 3, 4, 5 y 6.1 de este documento)

## Guardianes y agentes
(la tabla de agentes y cuándo se activan)
```

`CLAUDE.md` es el contrato. Todo lo demás cuelga de él, y `guardi-convencion` verifica que
nadie lo haya dejado obsoleto.

---

## 7. Parámetros del proyecto — el único punto de configuración

Todo lo anterior sirve tal cual en cualquier repositorio. Esta sección concentra lo único
que cambia de un proyecto a otro, para que no quede disperso por las plantillas. Resuelve
estos ocho parámetros antes de generar la estructura:

| Parámetro | Qué es | Cómo se decide |
|---|---|---|
| `<PROYECTO>` | Nombre y descripción en una línea | Lo que responderías a "¿qué es esto?" en diez segundos |
| `<COMANDO_BUILD>` | Build o typecheck contra la plataforma objetivo real, no contra la de desarrollo | Si el artefacto que se despliega difiere del que se compila local, verifica el que se despliega |
| `<COMANDO_TESTS>` | Suite unitaria completa | El comando que ya usas; si no existe, crearlo es el Gate 0 |
| `<COMANDO_LINT>` | Linter y formateo, con los avisos como error | Sin `-D warnings` (o equivalente) el linter se vuelve decorativo |
| `<COMANDO_DOMINIO>` | La verificación de dominio de la sección 5 | Pregunta: ¿qué regresión no detectarían mis tests unitarios? Ese es el test que falta |
| Restricciones 1..N | Lo que el proyecto no puede violar nunca, cada una con su comprobación asociada | Tres a cinco. Si son más de siete, no se respetan; si no son verificables por comando o por inspección de diff, no son restricciones sino deseos |
| Backlog inicial | 5–15 items priorizados en `docs/pendientes.md` | Concretos y verificables; nada de "mejorar el rendimiento" |
| Gate 0 | El primer salto de capacidad | Normalmente un spike que valida la decisión arquitectónica más cara de revertir |

### Los comandos, por stack

Referencia rápida para el bootstrap. Sustituye en `scripts/test.sh` y en el checklist de
`guardi-arquitectura`:

| Stack | build/typecheck | tests | lint |
|---|---|---|---|
| Rust | `cargo check --target <objetivo>` | `cargo test` | `cargo clippy -- -D warnings` |
| Node / TypeScript | `tsc --noEmit` o `npm run build` | `npm test` | `eslint . --max-warnings 0` |
| Python | `mypy .` o `pyright` | `pytest` | `ruff check .` |
| Go | `go build ./...` | `go test ./...` | `golangci-lint run` |
| JVM | `./gradlew assemble` | `./gradlew test` | `./gradlew check` |
| Otro | el comando que falla si el código no compila | el que corre toda la suite | el que falla ante un aviso |

### Las restricciones

Es el parámetro que más determina si la metodología funciona, porque es lo que
`guardi-arquitectura` verifica en cada cierre. Una restricción bien escrita nombra el
límite **y** cómo se comprueba. Familias habituales:

- **Plataforma objetivo única o dominante** — prohibiciones concretas de API que no
  existen ahí, verificadas por grep en el diff más el build cruzado.
- **Piso de hardware o de red** — presupuesto de tamaño, memoria o latencia, con la
  medición que lo confirma.
- **Frontera arquitectónica** — qué capa puede escribir qué estado; se verifica leyendo
  el diff en busca de escrituras desde el lado equivocado.
- **Compatibilidad hacia atrás** — API pública, formato de datos persistidos o schema; se
  verifica con un diff del contrato.
- **Higiene de git** — convención de ramas, commits atómicos, tag por gate.
- **Cobertura de verificación** — toda feature nueva trae test de regresión o demuestra
  que la verificación de dominio sigue pasando sin regenerar el baseline.

Elige las que apliquen, escríbelas numeradas en `CLAUDE.md` y cópialas al checklist de
`guardi-arquitectura`. Ambos archivos deben decir lo mismo: si divergen,
`guardi-convencion` lo reporta.

---

## 8. Anti-patrones (lo que rompe la metodología)

- **El executor documenta o commitea.** Se pierde la separación de evidencia y se paga
  documentación con el modelo caro. El executor deja diff y logs; nada más.
- **Prompts que especifican la implementación línea por línea.** Se desperdicia el
  criterio del modelo pesado y el resultado suele ser peor que dejarlo decidir.
- **README de gate optimista.** Un gate que dice "cerrado" cuando quedó algo a medias
  envenena todas las decisiones posteriores. El estado real, siempre, con lo pendiente
  listado.
- **Dar por válido el resumen del executor.** Abrir el log crudo y mirar los bordes.
  Precedente real: un resumen no mencionó la ausencia completa de un sistema de límites;
  solo apareció al auditar el log.
- **Backlog que acumula items completados.** `pendientes.md` solo tiene pendientes; si
  crece indefinidamente deja de leerse.
- **Cerrar gate sin los dos guardianes.** El tag y el merge a `main` son la única barrera
  de calidad estructural que tiene el proyecto.
- **Prompts que abarcan un gate entero.** Un prompt = una tarea atómica; si no, el diff
  es irrevisable y la documentación se vuelve genérica.
- **Definiciones de agentes desincronizadas** entre `.claude/agents/` y `.opencode/agents/`.

---

## 9. Checklist de bootstrap

- [ ] `CLAUDE.md` escrito, con restricciones numeradas y verificables
- [ ] `docs/bitacora.md` con encabezado e índice vacío
- [ ] `docs/pendientes.md` con el backlog inicial priorizado
- [ ] `docs/gates/estado.md` con la tabla vacía
- [ ] `.claude/agents/` con los tres agentes, placeholders resueltos
- [ ] `.opencode/agents/` espejo (si aplica)
- [ ] `scripts/test.sh` con la verificación de dominio real, no un stub
- [ ] Ramas `main` y `develop` creadas
- [ ] Gate 0 definido y su primer `prompt-ejecutar.md` escrito
