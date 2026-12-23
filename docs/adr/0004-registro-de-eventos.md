# 0004: Registro de eventos en SQLite

- Estado: aceptado por MiguelRumbo el 2026-12-23
- Fecha: 2026-12-23
- Decisores: [Claude→MiguelRumbo]
- Afecta a: hilos, contexto

## Contexto y problema

Para que otra IA continúe hace falta saber qué pasó, en orden, aunque la app se haya cerrado a la mitad.

## Opciones consideradas

1. Registro donde solo se agrega, más tablas normales para el estado actual.
2. Guardar solo el estado actual y los mensajes.
3. Reconstruir todo el estado únicamente desde los eventos.

## Decisión

La 1, en SQLite. La conversación nunca se edita; el estado de un hilo se guarda aparte para leerlo rápido. Ambos se escriben en la misma transacción.

## Consecuencias

### Positivas

- Se puede mostrar qué hizo cada IA y continuar tras un cierre.
- Un solo archivo local, sin servidor.

### Negativas

- El registro crece: hay que leerlo por páginas.
- El texto queda sin cifrar en el disco: ver [seguridad](../seguridad.md).
- Desde la primera versión hacen falta migraciones.

## Enlaces

- [Módulo hilos](../modulos/hilos.md)
