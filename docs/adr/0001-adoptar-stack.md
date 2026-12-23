# 0001 — Adoptar el stack dev-stack y su método de trabajo

- Estado: aceptado
- Fecha: 2026-12-23
- Decisores: [MiguelRumbo]
- Afecta a: todo el proyecto

## Contexto y problema

El proyecto lo construyen varias IAs en muchas sesiones. Sin método, cada sesión reinventa
estructura, pierde decisiones y deja código sin documentar.

## Opciones consideradas

1. Sin método: AGENTS.md / CLAUDE.md libres, documentación cuando se acuerde.
2. Stack dev-stack con arquitectura modular por contratos.
3. Stack dev-stack con carpeta plana (proyecto pequeño).

## Decisión

La opción 2. Se cumplen cuatro de las cinco señales del método: muchas funciones con ritmos distintos, mantenimiento a largo plazo, integraciones reemplazables y construcción por IA en muchas sesiones. MiguelRumbo pidió módulos y contratos de forma expresa.

## Consecuencias

### Positivas
- Contexto acotado por módulo para cada sesión.
- Toda decisión queda registrada.

### Negativas
- Sobrecarga inicial de docs y contratos.
- Indirección entre módulos (si opción 2).

## Enlaces

- docs/arquitectura.md
- Entrada de bitácora: 2026-12-23
