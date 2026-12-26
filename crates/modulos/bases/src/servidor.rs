//! PostgreSQL, MySQL y MariaDB. Cada consulta abre su propia conexión: así nunca queda una transacción a medias.

use crate::{CELDA, Pedido, recortar};
use contratos::bases::*;
use futures_util::TryStreamExt;
use sqlx::mysql::{MySqlConnectOptions, MySqlSslMode};
use sqlx::postgres::{PgConnectOptions, PgSslMode};
use sqlx::{AssertSqlSafe, Column, ConnectOptions, Connection, Database, Either, Executor, Row, SqlSafeStr};
use sqlx::{IntoArguments, MySql, Postgres, Statement, ValueRef, raw_sql};
use std::pin::pin;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const ENTRAR: Duration = Duration::from_secs(12);
const COLUMNAS_MAXIMAS: usize = 20_000;

const ESTRUCTURA_PG: &str = "SELECT c.table_schema, c.table_name, t.table_type, c.column_name, c.data_type \
    FROM information_schema.columns c JOIN information_schema.tables t \
    ON t.table_schema = c.table_schema AND t.table_name = c.table_name \
    WHERE c.table_schema NOT IN ('pg_catalog', 'information_schema') \
    ORDER BY c.table_schema, c.table_name, c.ordinal_position";
const ESTRUCTURA_MYSQL: &str = "SELECT c.TABLE_SCHEMA, c.TABLE_NAME, t.TABLE_TYPE, c.COLUMN_NAME, c.COLUMN_TYPE \
    FROM information_schema.COLUMNS c JOIN information_schema.TABLES t \
    ON t.TABLE_SCHEMA = c.TABLE_SCHEMA AND t.TABLE_NAME = c.TABLE_NAME \
    WHERE c.TABLE_SCHEMA NOT IN ('mysql', 'sys', 'information_schema', 'performance_schema') \
    AND (DATABASE() IS NULL OR c.TABLE_SCHEMA = DATABASE()) \
    ORDER BY c.TABLE_SCHEMA, c.TABLE_NAME, c.ORDINAL_POSITION";

/// Lo que cambia entre una y otra.
trait Sabor: Database {
    const QUIEN_SOY: &'static str;
    const SOLO_LEER: &'static str;
    fn cancelar(numero: &str) -> String;
    /// `None` es NULL.
    fn celda(fila: &Self::Row, n: usize) -> Option<String>;
    fn afectadas(fin: &Self::QueryResult) -> u64;
}

const NO_ES_TEXTO: &str = "(no es texto)";

impl Sabor for Postgres {
    const QUIEN_SOY: &'static str = "SELECT pg_backend_pid()";
    const SOLO_LEER: &'static str = "BEGIN READ ONLY";
    fn cancelar(numero: &str) -> String {
        format!("SELECT pg_cancel_backend({numero})")
    }
    fn celda(fila: &Self::Row, n: usize) -> Option<String> {
        let valor = fila.try_get_raw(n).ok()?;
        (!valor.is_null()).then(|| valor.as_str().unwrap_or(NO_ES_TEXTO).to_string())
    }
    fn afectadas(fin: &Self::QueryResult) -> u64 {
        fin.rows_affected()
    }
}

impl Sabor for MySql {
    const QUIEN_SOY: &'static str = "SELECT CONNECTION_ID()";
    const SOLO_LEER: &'static str = "START TRANSACTION READ ONLY";
    fn cancelar(numero: &str) -> String {
        format!("KILL QUERY {numero}")
    }
    fn celda(fila: &Self::Row, n: usize) -> Option<String> {
        let valor = fila.try_get_raw(n).ok()?;
        let texto = |v| <String as sqlx::Decode<MySql>>::decode(v).unwrap_or_else(|_| NO_ES_TEXTO.into());
        (!valor.is_null()).then(|| texto(valor))
    }
    fn afectadas(fin: &Self::QueryResult) -> u64 {
        fin.rows_affected()
    }
}

fn entender(error: sqlx::Error) -> ErrorBases {
    let corto = |texto: &str| recortar(&nucleo::tapar(texto), 400).0;
    match &error {
        sqlx::Error::Database(e) => {
            let codigo = e.code().unwrap_or_default().into_owned();
            // MySQL da el suyo aparte: 28000 es «no entras» en las dos.
            if codigo.starts_with("28") {
                ErrorBases::NoEntra(corto(e.message()))
            } else {
                ErrorBases::Fallo(corto(e.message()))
            }
        }
        otro => {
            let texto = otro.to_string();
            // sqlx no les da un tipo propio. Si cambia sus palabras, se enseñan tal cual.
            if texto.contains("invalid peer certificate") {
                ErrorBases::SinCertificado
            } else if matches!(otro, sqlx::Error::Io(_)) {
                ErrorBases::Fallo(
                    "Nada contesta en ese servidor y ese puerto. Revisa que la base esté encendida y que los datos sean \
                     correctos."
                        .into(),
                )
            } else if texto.contains("RSA auth backend disabled") {
                ErrorBases::PideCifrado
            } else if texto.contains("server does not support TLS") {
                ErrorBases::NoCifra
            } else {
                ErrorBases::Fallo(corto(&texto))
            }
        }
    }
}

/// Espera, mirando si la persona lo detuvo o si ya tardó demasiado.
async fn con_corte<T>(
    tarea: impl Future<Output = Result<T, sqlx::Error>>,
    pedido: &Pedido,
    limite: Duration,
) -> Result<T, ErrorBases> {
    let mut tarea = pin!(tarea);
    let hasta = Instant::now() + limite;
    loop {
        if let Ok(fin) = tokio::time::timeout(Duration::from_millis(100), &mut tarea).await {
            return fin.map_err(entender);
        }
        if pedido.detener.load(Ordering::SeqCst) {
            return Err(ErrorBases::Detenida);
        }
        if Instant::now() >= hasta {
            return Err(ErrorBases::Tarde);
        }
    }
}

async fn filas<DB: Sabor>(conexion: &mut DB::Connection, pedido: &Pedido) -> Result<Filas, sqlx::Error>
where
    for<'c> &'c mut DB::Connection: Executor<'c, Database = DB>,
    DB::Arguments: IntoArguments<DB>,
{
    let mut salida = Filas::default();
    if pedido.lee {
        // Preparar rechaza varias órdenes juntas: ninguna puede cerrar la transacción que viene y seguir.
        let preparada = (&mut *conexion).prepare(AssertSqlSafe(pedido.texto.clone()).into_sql_str()).await?;
        salida.columnas = preparada.columns().iter().map(|c| c.name().to_string()).collect();
        raw_sql(DB::SOLO_LEER).execute(&mut *conexion).await?;
    }
    // Las que cuentan como filas cambiadas aunque las devuelvan.
    let cambia = ["insert", "update", "delete", "replace", "merge", "with"];
    let cambia = cambia.contains(&crate::leer::primera(&pedido.texto).as_str());
    let (mut cambiadas, mut en_esta) = (0, 0_u64);
    let mut llega = raw_sql(AssertSqlSafe(pedido.texto.clone())).fetch_many(&mut *conexion);
    while let Some(paso) = llega.try_next().await? {
        match paso {
            Either::Left(fin) => {
                if en_esta == 0 || cambia {
                    cambiadas += DB::afectadas(&fin);
                }
                en_esta = 0;
            }
            Either::Right(fila) => {
                if en_esta == 0 {
                    salida.columnas = fila.columns().iter().map(|c| c.name().to_string()).collect();
                    salida.filas.clear();
                    salida.cortado = false;
                }
                en_esta += 1;
                if salida.filas.len() < pedido.tope {
                    let celdas = (0..fila.columns().len()).map(|n| {
                        DB::celda(&fila, n).map(|texto| {
                            let (corta, cortada) = recortar(&texto, CELDA);
                            salida.cortado |= cortada;
                            corta
                        })
                    });
                    let celdas = celdas.collect();
                    salida.filas.push(celdas);
                } else {
                    salida.cortado = true;
                    // Lo que cambia datos se deja acabar; lo que lee, no hace falta.
                    if pedido.lee {
                        break;
                    }
                }
            }
        }
    }
    salida.cambiadas = (!pedido.lee).then_some(cambiadas);
    Ok(salida)
}

async fn correr<DB: Sabor>(
    opciones: impl ConnectOptions<Connection = DB::Connection>,
    pedido: &Pedido,
) -> Result<Filas, ErrorBases>
where
    for<'c> &'c mut DB::Connection: Executor<'c, Database = DB>,
    DB::Arguments: IntoArguments<DB>,
{
    let mut conexion = con_corte(opciones.connect(), pedido, ENTRAR).await?;
    let quien = raw_sql(DB::QUIEN_SOY).fetch_one(&mut conexion);
    let quien = DB::celda(&con_corte(quien, pedido, ENTRAR).await?, 0).unwrap_or_default();
    let salida = con_corte(filas::<DB>(&mut conexion, pedido), pedido, pedido.limite).await;
    let a_medias = match &salida {
        Err(e) => matches!(e, ErrorBases::Detenida | ErrorBases::Tarde),
        Ok(filas) => pedido.lee && filas.cortado,
    };
    if a_medias && quien.bytes().all(|b| b.is_ascii_digit()) && !quien.is_empty() {
        // Soltar la conexión no detiene lo que el servidor ya está haciendo.
        let otra = async {
            let mut otra = opciones.connect().await?;
            raw_sql(AssertSqlSafe(DB::cancelar(&quien))).execute(&mut otra).await?;
            otra.close().await
        };
        let _ = tokio::time::timeout(Duration::from_secs(5), otra).await;
    } else {
        let _ = tokio::time::timeout(Duration::from_secs(2), conexion.close()).await;
    }
    salida
}

/// Windows tarda unos 2 s en dar por cerrada la dirección que `localhost` prueba primero, en cada consulta.
fn mas_directo(servidor: &str, puerto: u16) -> &str {
    const AQUI: std::net::Ipv4Addr = std::net::Ipv4Addr::LOCALHOST;
    let contesta = || std::net::TcpStream::connect_timeout(&(AQUI, puerto).into(), Duration::from_millis(300)).is_ok();
    if servidor.eq_ignore_ascii_case("localhost") && contesta() { "127.0.0.1" } else { servidor }
}

/// En un hilo aparte: quien llama puede estar dentro de otro motor de tareas, y ahí no se puede esperar.
pub fn consultar(donde: &DondeBase, clave: Option<&str>, pedido: &Pedido) -> Result<Filas, ErrorBases> {
    let DondeBase::Servidor { clase, servidor, puerto, base, usuario, cifrado } = donde else {
        return Err(ErrorBases::DatoInvalido("servidor".into()));
    };
    // Con el certificado comprobado el nombre importa.
    let servidor = if *cifrado == Cifrado::Comprobado { servidor.as_str() } else { mas_directo(servidor, *puerto) };
    let tarea = async {
        match clase {
            ClaseServidor::Postgres => {
                let mut como = PgConnectOptions::new_without_pgpass()
                    .host(servidor)
                    .port(*puerto)
                    .username(usuario)
                    .database(if base.is_empty() { "postgres" } else { base })
                    .application_name("Malacate")
                    .ssl_mode(match cifrado {
                        Cifrado::Comprobado => PgSslMode::VerifyFull,
                        Cifrado::SinComprobar => PgSslMode::Require,
                        Cifrado::Ninguno => PgSslMode::Disable,
                    });
                if let Some(clave) = clave {
                    como = como.password(clave);
                }
                correr::<Postgres>(como.disable_statement_logging(), pedido).await
            }
            ClaseServidor::MySql => {
                // Sin los ajustes que `sqlx` pone por su cuenta: la consulta debe comportarse como en cualquier otro
                // programa.
                let mut como = MySqlConnectOptions::new()
                    .host(servidor)
                    .port(*puerto)
                    .username(usuario)
                    .pipes_as_concat(false)
                    .no_engine_substitution(false)
                    .timezone(None)
                    .ssl_mode(match cifrado {
                        Cifrado::Comprobado => MySqlSslMode::VerifyIdentity,
                        Cifrado::SinComprobar => MySqlSslMode::Required,
                        Cifrado::Ninguno => MySqlSslMode::Disabled,
                    });
                if !base.is_empty() {
                    como = como.database(base);
                }
                if let Some(clave) = clave {
                    como = como.password(clave);
                }
                correr::<MySql>(como.disable_statement_logging(), pedido).await
            }
        }
    };
    let en_su_hilo = || {
        let motor = tokio::runtime::Builder::new_current_thread().enable_all().build();
        motor.map_err(|e| ErrorBases::Fallo(e.to_string()))?.block_on(tarea)
    };
    std::thread::scope(|s| s.spawn(en_su_hilo).join())
        .unwrap_or_else(|_| Err(ErrorBases::Fallo("La conexión se cerró de golpe.".into())))
}

pub fn estructura(donde: &DondeBase, clave: Option<&str>) -> Result<Vec<Tabla>, ErrorBases> {
    let DondeBase::Servidor { clase, .. } = donde else { return Ok(Vec::new()) };
    let texto = if *clase == ClaseServidor::Postgres { ESTRUCTURA_PG } else { ESTRUCTURA_MYSQL };
    let pedido = Pedido { tope: COLUMNAS_MAXIMAS, ..Pedido::para_leer(texto) };
    let mut tablas: Vec<Tabla> = Vec::new();
    for fila in consultar(donde, clave, &pedido)?.filas {
        let mut fila = fila.into_iter().map(Option::unwrap_or_default);
        let mut dato = || fila.next().unwrap_or_default();
        let (esquema, nombre, clase, columna, tipo) = (dato(), dato(), dato(), dato(), dato());
        if tablas.last().is_none_or(|t| t.nombre != nombre || t.esquema != esquema) {
            tablas.push(Tabla { esquema, nombre, vista: clase.contains("VIEW"), columnas: Vec::new() });
        }
        let suya = tablas.last_mut().map(|t| &mut t.columnas);
        suya.into_iter().for_each(|c| c.push(Columna { nombre: columna.clone(), tipo: tipo.clone() }));
    }
    Ok(tablas)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_94_una_base_apagada_se_dice_claro() {
        let apagada = sqlx::Error::Io(std::io::Error::from_raw_os_error(10061));
        assert!(matches!(entender(apagada), ErrorBases::Fallo(d) if d.starts_with("Nada contesta")));
    }

    #[test]
    fn rf_94_localhost_va_directo_solo_si_ahi_contesta() {
        let oye = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let puerto = oye.local_addr().unwrap().port();
        assert_eq!(mas_directo("localhost", puerto), "127.0.0.1");
        assert_eq!(mas_directo("otra.casa", puerto), "otra.casa");
        drop(oye);
        assert_eq!(mas_directo("localhost", puerto), "localhost");
    }
}
