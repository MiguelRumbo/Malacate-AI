# Módulo `motores`

- Estado: planeado
- Contrato: `crates/contratos/src/motores.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/motores/` · pantalla: `app/src/modulos/motores/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación

## Propósito

Habla con cada IA y traduce su idioma al de la app. Es el único lugar que sabe cómo funciona cada CLI.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `disponibles` | nada | lista de `Motor`: IA, versión, capacidades, cuenta | ninguno propio |
| `modelos` | IA | lista de `Modelo`: nombre, empresa, esfuerzos que admite y si admite Auto | `NoInstalado`, `SinSesion` |
| `iniciar` | IA, modelo, esfuerzo, modo, carpeta, paquete, sesión previa opcional, llave de ayudantes opcional | flujo de `EventoMotor` | `NoInstalado`, `SinSesion`, `VersionNoSoportada` |
| `responder` | sesión, decisión sobre un permiso | nada | `SesionCerrada` |
| `interrumpir` | sesión | nada | `SesionCerrada` |
| `cuota` | cuenta | `Cuota`: ventanas, porcentaje, reinicio y si es dato informado | `NoDisponible` |

### Eventos que emite

| Evento | Contiene | Cuándo |
|---|---|---|
| `motor.cambio` | IA, estado | se instala, pierde la sesión o cambia de versión |

### Puertos que necesita

| Puerto | Lo implementa |
|---|---|
| `Motor` | `claude`, `codex`, `antigravity`, `simulado` |

## Dependencias

- Del núcleo: configuración, eventos, errores.
- De otros contratos: ninguno.

## Cómo apagarlo

- Cada motor por separado: `motores.<ia>.activo = false`.
- Un motor apagado no aparece como disponible y `reparto` no lo elige.

## Flujo principal

1. Comprueba que la CLI existe, su versión y su sesión, sin leer credenciales.
2. La ejecuta en la carpeta del hilo.
3. Traduce cada línea a `EventoMotor`: texto, acción, permiso, límite, uso de contexto, consumo del turno, error o fin. El consumo sale ya en la [forma común](consumo.md#la-medición).
4. Al terminar o detener, cierra el proceso y todos sus hijos.

## Modelos, esfuerzo y modo

- Las listas de modelos y esfuerzos las informa cada CLI; no se fijan en el código.
- Se pueden elegir en cada turno.
- El **uso de contexto** (cuánto de la memoria de la conversación va lleno) es distinto de la cuota.

### Traducción de modos

Detalle en [capacidades de cada CLI](../investigacion/capacidades-cli.md#6-traducción-de-modos).

| Malacate | Claude | Codex (`app-server` / CLI) | Antigravity (ACP / CLI) |
|---|---|---|---|
| Plan | `--permission-mode plan` | `collaborationMode.mode="plan"`, `read-only`, `on-request` / `-s read-only -a on-request` | `plan` / `--mode plan` |
| Preguntar | `--permission-mode manual` | `read-only`, `on-request`, `approvalsReviewer="user"` / `-s read-only -a on-request` | `default` / sin `--mode`; usar ACP |
| Auto | `--permission-mode auto` | `workspace-write`, `on-request`, `auto_review` / `--approve-for-me` | `auto` / `--mode auto` |
| Sin freno | `--permission-mode bypassPermissions` | `danger-full-access`, `never` / `--dangerously-bypass-approvals-and-sandbox` | `--dangerously-skip-permissions` |

Si un motor o modelo no admite Auto, se cae a Preguntar, nunca a Sin freno. El freno propio de Malacate se agrega encima ([ADR 0006](../adr/0006-permisos-automaticos.md)).

## Decisiones de diseño

- Estrategia y adaptador: tres IAs con el mismo contrato y formatos distintos.
- Capa anticorrupción: ningún tipo propio de una CLI sale de su adaptador.
- Conversación en dos sentidos, porque los permisos necesitan respuesta a mitad del turno.
- Un límite solo se reconoce en señales de error, nunca en el texto que escribe la IA.

## Cómo probarlo

RF-01, RF-02, RF-14, RF-25 y RF-26. Cada adaptador se prueba con muestras guardadas de su CLI, sin red ni cuota. Todos pasan la misma prueba del contrato.

## Pendientes y riesgos

- Los formatos de las CLIs pueden cambiar sin aviso: se fija un rango de versiones probadas.
- Las conexiones candidatas (`codex app-server`, flujo JSON de Claude y `agy acp`) se confirman en la etapa 0.
- Falta comprobar de dónde sale el uso de contexto en cada CLI.
