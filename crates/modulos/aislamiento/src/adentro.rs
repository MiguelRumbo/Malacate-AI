//! Lo que corre dentro del encierro, antes que la IA: Malacate mismo, que lleva sus conexiones a la única salida.

/// Con esto Malacate sabe que lo abrieron para esto y no para enseñar su ventana.
pub const ARGUMENTO: &str = "adentro";

pub use unix::correr;

mod unix {
    use crate::linux::PUERTO_DE_SALIDA;
    use crate::red::{PUERTO, alguien_llego, tunel, unir};
    use std::collections::HashSet;
    use std::ffi::OsString;
    use std::io::{self, Write};
    use std::net::{Ipv4Addr, TcpListener, TcpStream};
    use std::os::unix::net::UnixStream;
    use std::os::unix::process::ExitStatusExt;
    use std::process::{Command, ExitCode};
    use std::thread;
    use std::time::Duration;

    const CADA: Duration = Duration::from_millis(400);

    /// `<enchufe> <puertos> -- <programa> <argumentos…>`. Termina como termine el programa.
    pub fn correr(mut argumentos: impl Iterator<Item = OsString>) -> ExitCode {
        let partes = (argumentos.next(), argumentos.next(), argumentos.next(), argumentos.next());
        let (Some(enchufe), Some(puertos), Some(_), Some(programa)) = partes else { return ExitCode::from(2) };
        let puertos: Vec<u16> = puertos.to_string_lossy().split(',').filter_map(|p| p.parse().ok()).collect();
        if let Err(error) = abrir(&enchufe, &puertos) {
            eprintln!("Malacate no pudo preparar la salida: {error}");
            return ExitCode::from(125);
        }
        match Command::new(&programa).args(argumentos).status() {
            Ok(fin) => ExitCode::from(fin.code().unwrap_or(128 + fin.signal().unwrap_or(0)) as u8),
            Err(error) => {
                eprintln!("{}: {error}", programa.to_string_lossy());
                ExitCode::from(127)
            }
        }
    }

    fn abrir(enchufe: &OsString, puertos: &[u16]) -> io::Result<()> {
        let salida = TcpListener::bind((Ipv4Addr::LOCALHOST, PUERTO_DE_SALIDA))?;
        let suyo = enchufe.clone();
        escuchar(salida, move |llega| {
            if let Ok(afuera) = UnixStream::connect(&suyo) {
                unir(Box::new(llega), Box::new(afuera));
            }
        });
        for puerto in puertos.iter().copied() {
            let suyo = enchufe.clone();
            let escucha = TcpListener::bind((Ipv4Addr::LOCALHOST, puerto))?;
            escuchar(escucha, move |llega| {
                let afuera =
                    UnixStream::connect(&suyo).and_then(|a| tunel(Box::new(a), &format!("127.0.0.1:{puerto}")));
                if let Ok(afuera) = afuera {
                    unir(Box::new(llega), afuera);
                }
            });
        }
        let propios: HashSet<u16> = puertos.iter().copied().chain([PUERTO_DE_SALIDA]).collect();
        let enchufe = enchufe.clone();
        thread::spawn(move || ensenar(&enchufe, &propios));
        Ok(())
    }

    fn escuchar(donde: TcpListener, atender: impl Fn(TcpStream) + Send + Sync + Clone + 'static) {
        thread::spawn(move || {
            for llega in donde.incoming().flatten() {
                let atender = atender.clone();
                thread::spawn(move || atender(llega));
            }
        });
    }

    /// Lo que un programa de adentro levanta se ve también afuera, en el mismo puerto: ahí está el navegador.
    fn ensenar(enchufe: &OsString, propios: &HashSet<u16>) {
        let mut vistos = HashSet::new();
        loop {
            let ahora = escuchan();
            vistos.retain(|p| ahora.contains(p));
            for puerto in ahora {
                if !propios.contains(&puerto) && vistos.insert(puerto) {
                    let enchufe = enchufe.clone();
                    thread::spawn(move || esperar_visita(&enchufe, puerto));
                }
            }
            thread::sleep(CADA);
        }
    }

    fn esperar_visita(enchufe: &OsString, puerto: u16) {
        while escuchan().contains(&puerto) {
            let Ok(mut afuera) = UnixStream::connect(enchufe) else { return };
            if write!(afuera, "{PUERTO}{puerto}\r\n\r\n").is_err() || !alguien_llego(&mut afuera) {
                // Afuera ese puerto está ocupado, o ya no hay quien escuche.
                thread::sleep(CADA * 5);
                continue;
            }
            thread::spawn(move || {
                let adentro =
                    TcpStream::connect((Ipv4Addr::LOCALHOST, puerto)).or_else(|_| TcpStream::connect(("::1", puerto)));
                if let Ok(adentro) = adentro {
                    unir(Box::new(adentro), Box::new(afuera));
                }
            });
        }
    }

    /// Los puertos en que algo de adentro espera conexiones.
    fn escuchan() -> HashSet<u16> {
        let de = |tabla: &str| {
            let texto = std::fs::read_to_string(tabla).unwrap_or_default();
            let puerto = |linea: &str| {
                let mut partes = linea.split_whitespace().skip(1);
                let (local, _, estado) = (partes.next()?, partes.next()?, partes.next()?);
                (estado == "0A").then(|| u16::from_str_radix(local.rsplit_once(':')?.1, 16).ok())?
            };
            texto.lines().skip(1).filter_map(puerto).collect::<Vec<_>>()
        };
        [de("/proc/net/tcp"), de("/proc/net/tcp6")].concat().into_iter().collect()
    }
}
