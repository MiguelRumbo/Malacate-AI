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
| `iniciar` | IA, carpeta, paquete, sesión previa opcional | flujo de `EventoMotor` | `NoInstalado`, `SinSesion`, `VersionNoSoportada` |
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
- Un motor apagado no aparece como disponible y `relevo` no lo elige.

## Flujo principal

1. Comprueba que la CLI existe, su versión y su sesión, sin leer credenciales.
2. La ejecuta en la carpeta del hilo.
3. Traduce cada línea a `EventoMotor`: texto, acción, permiso, límite, error o fin.
4. Al terminar o detener, cierra el proceso y todos sus hijos.

## Decisiones de diseño

- Estrategia y adaptador: tres IAs con el mismo contrato y formatos distintos.
- Capa anticorrupción: ningún tipo propio de una CLI sale de su adaptador.
- Conversación en dos sentidos, porque los permisos necesitan respuesta a mitad del turno.
- Un límite solo se reconoce en señales de error, nunca en el texto que escribe la IA.

## Cómo probarlo

RF-01, RF-02 y RF-14. Cada adaptador se prueba con muestras guardadas de su CLI, sin red ni cuota. Todos pasan la misma prueba del contrato.

## Pendientes y riesgos

- Los formatos de las CLIs pueden cambiar sin aviso: se fija un rango de versiones probadas.
- Las conexiones candidatas (`codex app-server`, flujo JSON de Claude y `agy acp`) se confirman en la etapa 0.
