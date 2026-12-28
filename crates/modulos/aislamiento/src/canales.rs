//! Varias conversaciones por un solo par de tubos: en Windows, entre lo encerrado y Malacate no hay otro camino.
//! Cada quien manda solo lo que el otro dijo que le cabe, para que una descarga lenta no detenga a las demás.

use crate::red::Tubo;
use std::collections::{HashMap, VecDeque};
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// La entrada y la salida del programa. Está abierto desde el principio.
const PRINCIPAL: u32 = 0;
const TROZO: usize = 32 * 1024;
const CABEN: usize = 256 * 1024;
/// Quien escribe del otro lado puede ser lo encerrado: no abre más que esto.
const ABIERTOS: usize = 256;

const ABRE: u8 = 1;
const DATOS: u8 = 2;
const FIN: u8 = 3;
const CABE: u8 = 4;
const CIERRA: u8 = 5;

fn candado<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct Estado {
    llegado: VecDeque<u8>,
    /// Ya no llega más.
    fin: bool,
    /// Lo que todavía le cabe al otro.
    cabe: usize,
    roto: bool,
}

#[derive(Default)]
struct Cuerda {
    estado: Mutex<Estado>,
    aviso: Condvar,
}

impl Cuerda {
    fn nueva() -> Arc<Self> {
        Arc::new(Self { estado: Mutex::new(Estado { cabe: CABEN, ..Estado::default() }), aviso: Condvar::new() })
    }

    fn cambiar(&self, como: impl FnOnce(&mut Estado)) {
        como(&mut candado(&self.estado));
        self.aviso.notify_all();
    }
}

pub struct Canales {
    escribe: Mutex<Box<dyn Write + Send>>,
    vivos: Mutex<HashMap<u32, Arc<Cuerda>>>,
    siguiente: AtomicU32,
}

impl Canales {
    pub fn nuevos(escribe: impl Write + Send + 'static) -> (Arc<Self>, Canal) {
        let principal = Cuerda::nueva();
        let yo = Arc::new(Self {
            escribe: Mutex::new(Box::new(escribe)),
            vivos: Mutex::new(HashMap::from([(PRINCIPAL, principal.clone())])),
            siguiente: AtomicU32::new(PRINCIPAL + 1),
        });
        let canal = Canal::de(&yo, PRINCIPAL, principal);
        (yo, canal)
    }

    pub fn abrir(self: &Arc<Self>) -> io::Result<Canal> {
        let (cual, cuerda) = (self.siguiente.fetch_add(1, Ordering::Relaxed), Cuerda::nueva());
        candado(&self.vivos).insert(cual, cuerda.clone());
        let canal = Canal::de(self, cual, cuerda);
        self.mandar(ABRE, cual, 0, &[])?;
        Ok(canal)
    }

    fn mandar(&self, que: u8, cual: u32, cuanto: usize, datos: &[u8]) -> io::Result<()> {
        let mut junto = Vec::with_capacity(9 + datos.len());
        junto.push(que);
        junto.extend(cual.to_le_bytes());
        junto.extend((cuanto as u32).to_le_bytes());
        junto.extend(datos);
        let mut escribe = candado(&self.escribe);
        escribe.write_all(&junto)?;
        escribe.flush()
    }

    /// Reparte lo que llega hasta que el otro lado cierra. Nunca espera a quien lee ni escribe: así no se traba.
    pub fn repartir(self: &Arc<Self>, de: impl Read, al_abrir: impl Fn(Canal)) {
        let _ = self.leer(de, al_abrir);
        for (_, cuerda) in candado(&self.vivos).drain() {
            cuerda.cambiar(|e| (e.fin, e.roto) = (true, true));
        }
    }

    fn leer(self: &Arc<Self>, mut de: impl Read, al_abrir: impl Fn(Canal)) -> io::Result<()> {
        let mal = || io::Error::other("lo que llegó no se entiende");
        loop {
            let (mut que, mut cual, mut cuanto) = ([0; 1], [0; 4], [0; 4]);
            de.read_exact(&mut que)?;
            de.read_exact(&mut cual)?;
            de.read_exact(&mut cuanto)?;
            let (cual, cuanto) = (u32::from_le_bytes(cual), u32::from_le_bytes(cuanto) as usize);
            if que[0] == ABRE {
                let cuerda = Cuerda::nueva();
                let mut vivos = candado(&self.vivos);
                if vivos.len() > ABIERTOS || vivos.contains_key(&cual) {
                    return Err(mal());
                }
                vivos.insert(cual, cuerda.clone());
                drop(vivos);
                al_abrir(Canal::de(self, cual, cuerda));
                continue;
            }
            let mut datos = Vec::new();
            if que[0] == DATOS {
                if cuanto > TROZO {
                    return Err(mal());
                }
                datos.resize(cuanto, 0);
                de.read_exact(&mut datos)?;
            }
            // De uno que ya se cerró aquí.
            let Some(cuerda) = candado(&self.vivos).get(&cual).cloned() else { continue };
            let mut de_mas = false;
            cuerda.cambiar(|e| match que[0] {
                DATOS if e.llegado.len() + datos.len() > CABEN => de_mas = true,
                DATOS => e.llegado.extend(&datos),
                FIN => e.fin = true,
                CABE => e.cabe = (e.cabe + cuanto).min(CABEN),
                CIERRA => (e.fin, e.roto) = (true, true),
                _ => de_mas = true,
            });
            if de_mas {
                return Err(mal());
            }
        }
    }
}

struct Dueno {
    canales: Arc<Canales>,
    cual: u32,
    cuerda: Arc<Cuerda>,
}

impl Drop for Dueno {
    fn drop(&mut self) {
        candado(&self.canales.vivos).remove(&self.cual);
        let _ = self.canales.mandar(CIERRA, self.cual, 0, &[]);
    }
}

#[derive(Clone)]
pub struct Canal(Arc<Dueno>);

impl Canal {
    fn de(canales: &Arc<Canales>, cual: u32, cuerda: Arc<Cuerda>) -> Self {
        Self(Arc::new(Dueno { canales: canales.clone(), cual, cuerda }))
    }

    /// Ya no se escribe más.
    pub fn terminar(&self) {
        let _ = self.0.canales.mandar(FIN, self.0.cual, 0, &[]);
    }
}

impl Read for Canal {
    fn read(&mut self, donde: &mut [u8]) -> io::Result<usize> {
        let cuerda = &self.0.cuerda;
        let mut estado = candado(&cuerda.estado);
        while estado.llegado.is_empty() && !estado.fin && !donde.is_empty() {
            estado = cuerda.aviso.wait(estado).unwrap_or_else(PoisonError::into_inner);
        }
        let n = estado.llegado.read(donde)?;
        drop(estado);
        if n > 0 {
            // Si el otro ya no está, lo que alcanzó a llegar vale igual.
            let _ = self.0.canales.mandar(CABE, self.0.cual, n, &[]);
        }
        Ok(n)
    }
}

impl Write for Canal {
    fn write(&mut self, que: &[u8]) -> io::Result<usize> {
        if que.is_empty() {
            return Ok(0);
        }
        let cuerda = &self.0.cuerda;
        let mut estado = candado(&cuerda.estado);
        while estado.cabe == 0 && !estado.roto {
            estado = cuerda.aviso.wait(estado).unwrap_or_else(PoisonError::into_inner);
        }
        if estado.roto {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let n = que.len().min(estado.cabe).min(TROZO);
        estado.cabe -= n;
        drop(estado);
        self.0.canales.mandar(DATOS, self.0.cual, n, &que[..n])?;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Tubo for Canal {
    fn otro(&self) -> io::Result<Box<dyn Tubo>> {
        Ok(Box::new(self.clone()))
    }

    fn cerrar(&self, _: Shutdown) {
        self.terminar();
    }

    /// El otro lado avisa cuando se va: no hace falta cansarse de esperar.
    fn esperar(&self, _: Option<Duration>) {}
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::red::unir;
    use std::net::{TcpListener, TcpStream};
    use std::sync::mpsc;
    use std::thread;

    type Lado = (Arc<Canales>, Canal);

    /// Dos lados unidos; el segundo entrega por aquí lo que le abren.
    fn dos() -> (Lado, Lado, mpsc::Receiver<Canal>) {
        let par = || {
            let escucha = TcpListener::bind("127.0.0.1:0").unwrap();
            let uno = TcpStream::connect(escucha.local_addr().unwrap()).unwrap();
            (uno, escucha.accept().unwrap().0)
        };
        let ((ida, llega), (vuelta, regresa)) = (par(), par());
        let (uno, otro) = (Canales::nuevos(ida), Canales::nuevos(vuelta));
        let (de_uno, de_otro) = (uno.0.clone(), otro.0.clone());
        let (enviar, abiertos) = mpsc::channel();
        thread::spawn(move || de_uno.repartir(regresa, drop));
        thread::spawn(move || de_otro.repartir(llega, |c| drop(enviar.send(c))));
        (uno, otro, abiertos)
    }

    #[test]
    fn rf_90_una_que_nadie_lee_no_detiene_a_las_demas() {
        let ((canales, mut principal), (_, mut suyo), abiertos) = dos();
        let mut lenta = canales.abrir().unwrap();
        let sin_leer = abiertos.recv().unwrap();
        let espera = thread::spawn(move || lenta.write_all(&vec![1; CABEN * 3]));
        let mucho: Vec<u8> = (0..CABEN * 5).map(|i| i as u8).collect();
        let esperado = mucho.clone();
        let manda = thread::spawn(move || {
            principal.write_all(&mucho).unwrap();
            principal.terminar();
        });
        let mut leido = Vec::new();
        suyo.read_to_end(&mut leido).unwrap();
        assert!(leido == esperado);
        manda.join().unwrap();
        // Quien no quiso leer se va, y quien le escribía se entera.
        drop(sin_leer);
        assert!(espera.join().unwrap().is_err());
    }

    #[test]
    fn rf_90_una_conexion_va_y_vuelve_por_un_canal() {
        let (uno, otro, abiertos) = dos();
        let servidor = TcpListener::bind("127.0.0.1:0").unwrap();
        let donde = servidor.local_addr().unwrap();
        thread::spawn(move || {
            let mut llega = servidor.accept().unwrap().0;
            let mut dicho = String::new();
            llega.read_to_string(&mut dicho).unwrap();
            llega.write_all(format!("oí {dicho}").as_bytes()).unwrap();
        });
        thread::spawn(move || {
            let _vive = otro;
            unir(Box::new(abiertos.recv().unwrap()), Box::new(TcpStream::connect(donde).unwrap()));
        });
        let mut canal = uno.0.abrir().unwrap();
        canal.write_all(b"hola").unwrap();
        canal.terminar();
        let mut dicho = String::new();
        canal.read_to_string(&mut dicho).unwrap();
        assert_eq!(dicho, "oí hola");
    }

    #[test]
    fn rf_90_lo_que_no_se_entiende_corta_y_no_se_acumula() {
        let de_mas = [&[DATOS][..], &0u32.to_le_bytes(), &(TROZO as u32 + 1).to_le_bytes(), &[0; 64]].concat();
        let (canales, mut principal) = Canales::nuevos(io::sink());
        canales.repartir(&*de_mas, drop);
        assert_eq!(principal.read(&mut [0; 8]).unwrap(), 0);
        assert!(principal.write(b"a").is_err());
        let uno = [&[DATOS][..], &0u32.to_le_bytes(), &(TROZO as u32).to_le_bytes(), &vec![7; TROZO]].concat();
        let (canales, mut principal) = Canales::nuevos(io::sink());
        canales.repartir(&*uno.repeat(CABEN / TROZO + 2), drop);
        let mut leido = Vec::new();
        principal.read_to_end(&mut leido).unwrap();
        assert_eq!(leido.len(), CABEN);
    }
}
