# Módulo `docker`

- Estado: construido, probado con Docker de verdad en Linux; en Windows solo compila y pasan las pruebas que no lo necesitan. Viene apagado
- Contrato: `crates/contratos/src/docker.rs` · versión 0.1.0
- Código: `crates/modulos/docker/` · pantalla: `app/src/modulos/docker/`

## Propósito

Administrar los contenedores de la persona con su programa `docker` ([ADR 0043](../adr/0043-extensiones-y-docker.md)).

## Contrato

| Función | Qué hace |
|---|---|
| `estado()` | Si está instalado, si contesta, su versión y si está en otro equipo |
| `contenedores()`, `medidas()` | Todos, con su grupo de Compose; CPU y memoria de los que corren |
| `mover(contenedor, orden)` | Encender, detener, reiniciar, pausar, seguir o quitar. Quitar solo si está detenido, y deja sus volúmenes |
| `registros(contenedor, lineas)` | Lo último que escribió, sin colores ni códigos |
| `correr(contenedor, orden)` | Un comando con `sh`, hasta 60 segundos y sin poder preguntar |
| `imagenes()`, `quitar_imagen(imagen)` | No quita una en uso |
| `prestar(contenedor, acceso)` | Qué puede hacer una IA. Se recuerda por nombre y por el Docker en el que está |

Errores: `Apagada`, `SinPrograma`, `SinServicio`, `NoExiste`, `EnMarcha`, `EnUso`, `OrdenVacia`, `MuyLargo`, `Tarde` y `Fallo(lo que dijo Docker)`.

## Lo que ve una IA

`extension_docker_ver` y `extension_docker_registros` leen. `extension_docker_mover` y `extension_docker_ejecutar` siempre preguntan; una IA no puede quitar contenedores ni imágenes. Los secretos conocidos se tapan antes de contestarle.

## Cómo apagarlo

En Extensiones. Viene apagado.

## Cómo probarlo

`cargo test -p docker`. Con Docker abierto, `cargo test -p docker -- --include-ignored` crea y borra sus propios contenedores. Con `MALACATE_SIMULADO=1`, escribe `docker <contenedor> registros` o `docker <contenedor> reiniciar` a la IA simulada.

## Pendientes

- Probarlo en Windows con Docker Desktop.
- Crear contenedores, levantar un `compose.yaml` y una consola dentro de un contenedor.
