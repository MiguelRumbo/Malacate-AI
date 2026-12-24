# 0010: Sesiones en dos sentidos y freno decidido por la app

- Estado: aceptado para la etapa 0; se revisa con el ensayo real
- Fecha: 2026-12-23
- Decisores: [Claude→MiguelRumbo]
- Afecta a: motores, permisos

## Contexto y problema

El [ADR 0006](0006-permisos-automaticos.md) pide un freno igual para todas las IAs. Los modos automáticos de las CLIs no lo dan: Claude bloquea y sigue, Codex usa su propio revisor y Antigravity pregunta según su criterio.

## Opciones consideradas

1. Usar el modo automático de cada CLI y agregarle reglas para preguntar.
2. Pedir a cada CLI que consulte a Malacate, y que Malacate responda sola lo permitido.

## Decisión

La 2. En Auto, la CLI pregunta y `permisos` contesta en el momento. Solo llega a la persona lo de la lista de frenos o lo que no se puede clasificar. Reemplaza la fila «Auto» de la traducción de modos.

| Modo | Claude | Codex | Antigravity |
|---|---|---|---|
| Preguntar y Auto | `manual` | perfil propio que solo lee el proyecto, `on-request`, revisa `user` | ACP, modo `default` |

La conversación es en dos sentidos: `Motor::iniciar` abre una `Sesion`; `siguiente` entrega el próximo evento, y `responder` e `interrumpir` actúan a mitad del turno. Usa hilos de la librería estándar, sin un sistema asíncrono.

Dependencias: `serde` y `serde_json` para leer lo que informan las CLIs, y `tempfile` para las carpetas de prueba, también en el programa `ensayo`. Son las más usadas de Rust para esto, con licencia MIT o Apache-2.0.

## Consecuencias

### Positivas

- Una sola regla para las tres IAs, que se prueba sin gastar cuota.
- La persona ve el mismo comportamiento tras un relevo.

### Negativas

- No se aprovecha el revisor propio de cada CLI.
- La app solo decide sobre lo que la CLI consulta. Claude no consulta algunas lecturas.
- Si Malacate no reconoce un comando, pregunta de más.
- Codex consulta cada cambio. Con su encierro normal leía todo el disco, y borraba o publicaba en un remoto local sin consultar; por eso usa un perfil propio. Si no lo acepta, el turno no empieza.
- Un comando aprobado en Codex corre fuera de su encierro, igual que en Claude.

## Enlaces

- [Módulo permisos](../modulos/permisos.md)
- [Plan de la etapa 0](../planes/2026-12-23-etapa-0-prueba-real.md)
