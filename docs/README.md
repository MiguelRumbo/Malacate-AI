# Documentación de Malacate AI

Índice. Debe caber en una pantalla. Cada módulo tiene su propio archivo.

## Mapa

- [Diseño del producto](specs/2026-12-23-malacate-design.md): qué es, etapas y decisiones que faltan
- [Requisitos](requisitos.md): qué debe hacer y cómo se comprueba
- [Arquitectura](arquitectura.md) — dónde está cada cosa, módulos, contratos y patrones
- [Bitácora](BITACORA.md) — historial de trabajo y decisiones
- [Lecciones](LECCIONES.md) — errores e imprevistos, y la regla que los evita
- [Seguridad](seguridad.md) — datos, amenazas, controles, riesgos aceptados
- [ADRs](adr/) — decisiones estructurales
- [Planes](planes/) — planes de implementación por tema

## Módulos

| Módulo | Estado | Contrato | Doc |
|---|---|---|---|
| nucleo | planeado, etapa 0 | sin contrato | [arquitectura.md](arquitectura.md) |
| proyectos | planeado, etapa 1 | 0.1.0 borrador | [modulos/proyectos.md](modulos/proyectos.md) |
| hilos | planeado, etapa 1–2 | 0.1.0 borrador | [modulos/hilos.md](modulos/hilos.md) |
| motores | planeado, etapa 0 | 0.1.0 borrador | [modulos/motores.md](modulos/motores.md) |
| relevo | planeado, etapa 1 | 0.1.0 borrador | [modulos/relevo.md](modulos/relevo.md) |
| contexto | planeado, etapa 1 | 0.1.0 borrador | [modulos/contexto.md](modulos/contexto.md) |
| permisos | planeado, etapa 1 | 0.1.0 borrador | [modulos/permisos.md](modulos/permisos.md) |
| git | planeado, etapa 1–2 | 0.1.0 borrador | [modulos/git.md](modulos/git.md) |

Los módulos de las etapas 3 a 6 tendrán su documento cuando se diseñen.

Estados: `planeado` · `activo` · `apagado` · `deprecado`

## Guías

- [Entorno de trabajo con IA](guias/entorno-ia.md): plugins, skills y qué usar en cada fase
- [Sistema visual](../.interface-design/system.md): colores, tipografía y componentes
