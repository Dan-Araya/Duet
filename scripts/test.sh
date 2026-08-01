#!/usr/bin/env bash
# scripts/test.sh — arnés único de verificación de Duet.
# Cada bloque imprime PASS/FAIL; termina con código != 0 si algo falla.

set -uo pipefail

cd "$(dirname "$0")/.." || exit 1

fail=0
run() {  # run "<nombre>" <comando...>
  echo "── $1"
  if "${@:2}"; then echo "   PASS"; else echo "   FAIL"; fail=1; fi
}

run "build/typecheck"  cargo check --all-targets --quiet
# --test-threads=1: GTK no es thread-safe y se inicializa una sola vez por proceso.
run "tests unitarios"  cargo test --quiet -- --test-threads=1
run "lint"             cargo clippy --all-targets --quiet -- -D warnings

# La verificación de dominio necesita el binario compilado, no solo chequeado.
cargo build --quiet
echo "── smoke (arranque real)"
if scripts/smoke.sh; then echo "   PASS"; else echo "   FAIL"; fail=1; fi

echo
[ "$fail" -eq 0 ] && echo "TODO OK" || echo "HAY FALLOS"
exit "$fail"
