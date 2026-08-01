#!/usr/bin/env bash
# scripts/smoke.sh — verificación de dominio de Duet.
#
# Lanza la app de verdad y falla si al arrancar aparece un panic de Rust o un
# diagnóstico de GTK/GLib. Los errores de GTK no rompen la compilación ni lanzan
# excepciones: salen por stderr y se ignoran solos. Este script es lo único que
# los convierte en un fallo.
#
# Necesita una sesión gráfica. Sin display reporta SKIP, nunca PASS.

set -uo pipefail

cd "$(dirname "$0")/.." || exit 1

BIN=target/debug/duet
ESPERA="${DUET_SMOKE_ESPERA:-6}"
LOG="logs/smoke-$(date +%Y%m%d-%H%M%S).log"

# Patrones que convierten el arranque en un fallo. MESA-INTEL y otros avisos del
# driver no cuentan: no son nuestros y no los podemos arreglar desde acá.
PATRONES='panicked at|Gtk-WARNING|Gtk-CRITICAL|GLib-CRITICAL|GLib-GObject-|Adw-WARNING|Adw-CRITICAL|assertion .* failed'

if [ -z "${WAYLAND_DISPLAY:-}" ] && [ -z "${DISPLAY:-}" ]; then
  echo "   SKIP — no hay sesión gráfica (ni WAYLAND_DISPLAY ni DISPLAY)"
  exit 0
fi

if [ ! -x "$BIN" ]; then
  echo "   FAIL — no existe $BIN; corré 'cargo build' antes"
  exit 1
fi

mkdir -p logs

setsid "$BIN" > "$LOG" 2>&1 < /dev/null &
pid=$!

sleep "$ESPERA"

# Que siga vivo es parte de la prueba: si panicó, ya murió.
if ! kill -0 "$pid" 2>/dev/null; then
  echo "   FAIL — la app murió antes de los ${ESPERA}s"
  echo "   log: $LOG"
  grep -nE "$PATRONES" "$LOG" | head -10
  exit 1
fi

kill "$pid" 2>/dev/null
wait "$pid" 2>/dev/null

if grep -qE "$PATRONES" "$LOG"; then
  echo "   FAIL — diagnósticos en el arranque:"
  grep -nE "$PATRONES" "$LOG" | head -10
  echo "   log completo: $LOG"
  exit 1
fi

echo "   arrancó ${ESPERA}s sin diagnósticos · log: $LOG"
exit 0
