# Agentes

Revisa [`CLAUDE.md`](CLAUDE.md): arquitectura, restricciones, flujo de trabajo y
guardianes están todos ahí.

Lo mínimo antes de tocar nada:

- Una tarea = un `prompt-ejecutar.md` en la raíz. Si el archivo existe, hay trabajo
  pendiente; si no existe, el proyecto está al día.
- Rama por tarea, siempre, desde `develop`.
- El executor **no documenta, no commitea, no pushea**: deja el diff y los logs. De cerrar
  el ciclo se encarga `guardi-docs`.
- Verificación: `scripts/test.sh`.
