# Módulo `nucleo`

- Estado: activo
- Contrato: `crates/nucleo/src/lib.rs` · versión 0.5.0 (los avisos viajan según `crates/contratos/src/avisos.rs`)
- Responsable de la decisión de crearlo: [Claude→MiguelRumbo], 2026-12-23

## Propósito

Lo que todos los módulos comparten: la base de datos local, los avisos, el candado que impide abrir la app dos veces, el reloj y quitar secretos de un texto.

## Contrato

### Servicios que expone
| Servicio | Método | Entrada | Salida | Errores |
|---|---|---|---|---|
| `Base` | `abrir` | ruta del archivo | `Base`; crea la carpeta que falte | `Sql`, `Archivo` |
| `Base` | `migrar` | módulo y sus pasos SQL | aplica los que falten | `MasNueva`, `Sql` |
| `Base` | `con` | función sobre la conexión | lo que devuelva la función | `Sql` |
| `Base` | `limpiar` | | vacía el `-wal` | `Sql` |
| `Base` | `antes_de_cambiar` | función sobre la conexión | se corre una vez, antes del primer paso que cambie datos ya guardados; si falla, no se cambia nada | el suyo |
| `Respaldos` | `listar`, `hacer`, `diario`, `borrar`, `ruta` | clase o nombre | respaldos según `crates/contratos/src/respaldos.rs` 0.1.0 | `Sql`, `Archivo` |
| `Respaldos` | `pedir_volver`, `volver_si_se_pidio` | nombre | se pide con la app abierta y se cumple al abrirla, antes de `Base::abrir` | `Archivo` |
| `Avisos` | `publicar` | `Aviso` | nada; no espera a nadie | |
| `Avisos` | `escuchar` | | receptor de los avisos siguientes | |
| función | `candado` | carpeta de datos | `Candado`; se suelta al descartarlo o al cerrar el proceso | `YaAbierta`, `Archivo` |
| función | `ahora` | | milisegundos Unix | |
| función | `abrir_afuera` | `&str` | abre en el navegador una dirección de github.com, de una sesión de nube de Claude o Codex (para lo que se mandó antes de retirarla), o de este equipo; ninguna otra | `io::Error` |
| función | `leer_ajustes`, `guardar_ajustes` | `Base`, `Ajustes` | los ajustes de toda la app; lo que falte queda en su valor inicial | `Sql` |
| función | `de_la_nube`, `ver_en_la_nube`, `nube_leida` | `Base` | lo que quedó de «Mandar a la nube», para decirlo una vez ([ADR 0072](../adr/0072-rediseno-simple-con-imagen-y-vidrio.md)). Se retiran en la versión que sigue, con sus dos tablas | `Sql` |
| función | `leer_equipo` | carpeta de datos | CPU, tarjeta de video, memoria y disco (`contratos::equipo` 0.2.0). En Linux, de `/proc` y `df`; en Windows y macOS, con `sysinfo` ([ADR 0029](../adr/0029-terminal-propia-y-medidores.md)). La tarjeta, con `nvidia-smi` o lo que informa AMD en Linux ([ADR 0057](../adr/0057-medir-la-tarjeta-de-video.md)). Lo que falte es `None` | |
| función | `carpeta_de_trabajo` | ruta y carpeta personal | la ruta real, si se le puede abrir a una IA | texto para la persona |
| función | `ruta_real` | ruta | la ruta sin enlaces ni `..`, escrita como la escriben Git y las IAs. Es la única que resuelve rutas: `clippy.toml` no deja usar `canonicalize` | `io::Error` |
| función | `a_la_vez` | lista y función | los resultados en el mismo orden, hasta ocho a la vez | |
| tipo | `Turnos` | quién, cuántos caben, cuándo cortar y tope | cómo entró: directa, tras esperar, cansada o cortada. Los comparten hilos y pipelines ([ADR 0061](../adr/0061-turnos-para-lo-pesado.md)) | |
| función | `pesado` | un comando | si compila o prueba. Lo que no reconoce, no | |
| función | `tapar` | texto | el mismo texto con los secretos reconocibles tapados | |
| función | `correr_comando` | `Aislamiento`, proyecto, orden, carpeta y cuándo cortar | nada. Corre lo que la persona escribió, con el bloqueo del proyecto y hasta 15 minutos; al salir corta todo lo que abrió | `FalloComando` |
| función | `buscar_programa`, `correr_programa` | nombre; orden, hora límite y tope | un programa del `PATH`, y lo que contestó, sin consola y sin poder preguntar. Al pasarse corta todo su grupo | `NoCorrio` |
| función | `sin_consola`, `en_su_grupo` | `Command` | lo mismo, para que Windows no le abra una ventana de terminal. Todo programa pasa por una de las dos; una prueba lee el código y falla si alguno no lo hace (RF-111) | |

También reexporta `rusqlite`, para que los módulos usen la misma versión.

### Eventos que emite

Ninguno propio: reparte los de los demás.

### Puertos que necesita (quién los implementa)

Ninguno.

## Dependencias

- De otros contratos: `avisos` (solo el tipo `Aviso`) y `ajustes` 0.17.0 (`crates/contratos/src/ajustes.rs`).
- De fuera: `rusqlite` con SQLite incluido ([ADR 0011](../adr/0011-dependencias-de-la-ventana.md)).

## Cómo apagarlo

No se apaga.

## Flujo principal

1. La app toma el `candado` de la carpeta de datos. Si ya está tomado, avisa y se cierra sin tocar la base.
2. Abre la `Base`.
3. Cada módulo llama a `migrar` con sus pasos.
4. Los módulos guardan con `con` y después publican el aviso.

## Decisiones de diseño

- Un ajuste guardado con un valor que ya no existe no tira los demás: el fondo «Tejido» se lee como Sierra y «Liso» como sin imagen. (2027-01-01, [Claude])
- Una sola conexión compartida, con turnos: basta para una persona en un equipo. (2026-12-23, [Claude])
- `Respaldos` no sabe de tablas: la app le pasa qué tapar en cada copia ([ADR 0034](../adr/0034-respaldos-y-que-viajaria.md)). (2026-12-24, [Claude])
- La versión de cada módulo se guarda en la tabla `migraciones`. Cada paso y su versión se guardan juntos: si falla, no queda nada a medias. Los pasos ya publicados no se editan; solo se agregan al final. (2026-12-23, [Claude])
- Una base de una versión más nueva no se toca: `MasNueva`. (2026-12-23, [Claude])
- `secure_delete`: lo que se borra o se tapa se sobrescribe en el archivo. El `-wal` guarda rastro hasta vaciarlo: lo hace `Base::limpiar`, que `hilos` llama al tapar un mensaje. (2026-12-23, [Claude])
- WAL, claves foráneas, `synchronous=FULL` y 5 s de espera si está ocupada. (2026-12-23, [Claude])
- En Linux y macOS, lo que se crea es solo de la persona: carpeta `0700`, archivos `0600` desde que nacen (también `-wal` y `-shm`). No se cambian los permisos de lo que ya existía. (2026-12-23, [Claude])
- Si un hilo falla mientras usa la base, los demás siguen. (2026-12-23, [Claude])

- En Windows, `ruta_real` quita el prefijo `\\?\` que pone el sistema: Git no abre esas rutas y no son iguales a las de las IAs. Una ruta de 260 letras o más lo conserva, porque sin él no se abre. (2026-12-25, [Claude])

## Cómo probarlo

```
cargo test -p nucleo
```
Cubre: actualizar una base anterior, rechazar una más nueva, un paso que falla, permisos de los archivos, la segunda app, oyentes cerrados y un fallo a mitad de una consulta. Usa carpetas temporales.

## Pendientes y riesgos

- En Windows no se lee la tarjeta de video de AMD ni de Intel ([ADR 0057](../adr/0057-medir-la-tarjeta-de-video.md)).
- En Windows no se fijan permisos propios: quedan los de la carpeta de la persona.
