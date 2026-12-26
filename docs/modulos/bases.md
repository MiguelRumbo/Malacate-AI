# Módulo `bases`

- Estado: construido, probado en Linux con PostgreSQL 17, MySQL 8.4, MariaDB 11, SQLite y DynamoDB Local; en Windows, PostgreSQL y SQLite ([prueba](../investigacion/2026-12-25-pruebas-todo-junto-windows.md)). Viene apagado
- Contrato: `crates/contratos/src/bases.rs` · versión 0.1.0
- Código: `crates/modulos/bases/` · pantalla: `app/src/modulos/bases/`

## Propósito

Conectarse a una base de datos, ver sus tablas y ejecutar consultas ([ADR 0044](../adr/0044-bases-de-datos.md)).

## Contrato

| Función | Qué hace |
|---|---|
| `conexiones()`, `guardar(id, ficha)`, `quitar(id)` | Las guardadas. La ficha nunca lleva la contraseña |
| `abrir(id, clave)`, `cerrar(id)` | Entra una vez para comprobar. La clave se queda en la memoria |
| `estructura(id)`, `columnas(id, tabla)` | Tablas, vistas y columnas. En DynamoDB, sus llaves |
| `consultar(id, texto, confirmada)` | Si puede cambiar datos contesta `PideConfirmar` y no hace nada |
| `detener(id)` | Corta lo que corre en esa conexión, también en el servidor |
| `prestar(id, acceso)` | Qué puede hacer una IA. Cambiar a dónde lleva una conexión se la quita |
| `perfiles()` | Los nombres de los perfiles de la AWS CLI |

Los errores de cifrado dicen qué elegir: `SinCertificado`, `PideCifrado` y `NoCifra`. `NoEntra` y `Base` llevan lo que dijo la base.

## Cómo se lee sin cambiar nada

| Base | Candado |
|---|---|
| PostgreSQL, MySQL, MariaDB | Transacción `READ ONLY` y una sola orden preparada |
| SQLite | El archivo se abre sin permiso de escribir |
| DynamoDB | Solo pasa `SELECT` |

## Lo que ve una IA

`extension_bases_ver`, `extension_bases_estructura` y `extension_bases_consultar` leen. `extension_bases_cambiar` siempre pregunta, con el texto completo. Solo usa conexiones prestadas y ya abiertas por la persona; nunca ve la contraseña.

## Cómo apagarlo

En Extensiones. Viene apagado; al apagarlo se olvidan las contraseñas.

## Cómo probarlo

`cargo test -p bases` prueba SQLite. Con Docker y la AWS CLI, `.github/bases-de-prueba.sh` levanta los servidores, `cargo test -p bases -- --include-ignored` los usa y `.github/bases-de-prueba.sh quitar` los borra.

## Pendientes

- Una cuenta de AWS de verdad y, en Windows, MySQL, MariaDB y DynamoDB.
- Guardar la contraseña en el banco, cuando otra persona revise su cifrado.
- Túnel SSH, certificado propio (RDS), SQL Server y MongoDB.
