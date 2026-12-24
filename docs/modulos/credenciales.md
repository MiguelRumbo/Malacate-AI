# Módulo `credenciales`

- Estado: activo; no existe hasta que la persona crea su contraseña maestra
- Contrato: `crates/contratos/src/credenciales.rs` · versión 0.1.0
- Responsable de la decisión de crearlo: [MiguelRumbo], 2026-12-24

## Propósito

Guardar cifradas las contraseñas de la persona para que Malacate entre a una página por ella, sin que ninguna IA las vea ([ADR 0032](../adr/0032-banco-de-credenciales.md)).

## Contrato

### Servicios que expone
| Método | Qué hace | Errores |
|---|---|---|
| `estado` | Sin crear, cerrado o abierto. No cuenta como uso | |
| `crear`, `abrir`, `cambiar_maestra` | Tardan a propósito: 64 MB y tres vueltas por intento | `MaestraDebil`, `YaExiste`, `NoAbre`, `BancoDanado` |
| `cerrar` | Quita la llave de la memoria. También sola, a los 10 minutos sin uso y al cerrar la app | |
| `lista`, `guardar`, `borrar`, `borrar_todo` | La contraseña entra, pero nunca sale hacia la pantalla | `BancoCerrado`, `SitioInvalido`, `SitioDeDinero`, `FaltaClave`, `NoEsta` |
| `elegir`, `olvidar_eleccion` | La persona dice con cuál entra un hilo a un sitio. Vale una vez y un minuto | `OtroSitio`, `SitioDeDinero` |
| `tomar` | La entrega a quien la escribe en la página | |

### Eventos que emite

Ninguno.

### Puertos que necesita

Ninguno. `navegador` lo recibe como `dyn Credenciales`.

## Dependencias

- De otros contratos: ninguno. El nombre del sitio lo da `navegador::sitio` antes de guardar.
- De fuera: `argon2` y `chacha20poly1305`, aprobadas por MiguelRumbo.

## Cómo apagarlo

«La olvidé» borra el archivo. Sin él, a las IAs no se les ofrece `navegador_entrar`.

## Decisiones de diseño

- Un archivo propio, `credenciales.banco`: marca, sal, número al azar y todo lo demás cifrado. No va en los respaldos.
- `Secreto` no se puede imprimir ni guardar, y se borra al soltarlo.
- Cada uso vuelve a leer y descifrar el archivo: en memoria solo queda la llave.
- Al cambiar de sitio una contraseña hay que escribirla otra vez.

## Cómo probarlo

`cargo test -p credenciales -p navegador`, y el paso 15 de [probar la rama](../guias/probar-la-rama.md).

## Pendientes

- Códigos de un solo uso, tarjetas y sacar una copia del archivo desde la pantalla.
- Verlo con un sitio de internet y en Windows.
