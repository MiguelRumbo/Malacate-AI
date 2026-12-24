# Módulo `nube`

- Estado: construido con una nube simulada; apagado de fábrica
- Contrato: `crates/contratos/src/nube.rs` · versión 0.1.0
- Código: `crates/modulos/nube/` · pantalla: `app/src/modulos/nube/`

## Propósito

Mandar un encargo a la nube de Claude o de Codex, sabiendo antes qué sale de este equipo y a quién ([ADR 0035](../adr/0035-mandar-a-la-nube-de-una-ia.md)).

## Contrato

| Función | Qué hace |
|---|---|
| `revisar(proyecto, hilo)` | Repositorio, rama y commit que se irían, y a qué IAs dejó la persona. No manda nada |
| `permitir(proyecto, ia, si)` | Deja o no que esa IA reciba el proyecto |
| `mandar(proyecto, hilo, que, tamano)` | Prepara la copia suelta y abre la CLI en la terminal del hilo |
| `mandados(proyecto)`, `olvidar(id)` | Los últimos 50. Olvidar solo lo quita de la lista: en la nube sigue |
| `ver(id)` | Abre su página en el navegador de la persona |

Errores: `Apagada`, `SinPermiso`, `NoRecibe`, `NoInstalada`, `SinPublicar`, `Cambio`, `Ocupada`, `TextoVacio`, `MuyLargo`, `NoExiste` y `Fallo(por qué)`.

Emite `Aviso::Nube` cuando encuentra dónde ver una sesión.

## Dependencias

- De otros contratos: `git` (`aparte`), `github` (`salida`, `en_el_servidor`), `terminal` (`correr`, `ocupada`, `leer`) y `motores` (solo `Ia`).
- El puente le da la carpeta de cada hilo y el programa de cada IA.

## Cómo apagarlo

En Ajustes, «Dejar mandar trabajo a la nube». Viene apagado.

## Cómo probarlo

`cargo test -p nube`, y el paso 16 de [probar la rama](../guias/probar-la-rama.md). Con `MALACATE_SIMULADO=1` corre un programa que solo repite lo que recibió.

## Pendientes

- Mandar uno de verdad con cada cuenta, con el sí de MiguelRumbo.
- Seguir hablando con una sesión de Claude desde aquí.
