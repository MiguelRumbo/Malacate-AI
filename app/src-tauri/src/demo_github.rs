//! Un GitHub inventado, para ver esa parte de la ventana sin cuenta ni internet: MALACATE_SIMULADO=1.

use contratos::git::{ErrorGit, Git};
use contratos::github::*;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

const ULTIMA: &str = r#"{
  "version": "9.9.9",
  "notes": "Versión inventada para probar el aviso.\n\n- Malacate abre más rápido.\n- Se corrigen detalles de la ventana.",
  "pub_date": "2026-12-25T12:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "url": "https://github.com/MiguelRumbo/Malacate-AI/releases/download/v9.9.9/Malacate_9.9.9_x64-setup.exe",
      "signature": "firma-de-mentira"
    },
    "linux-x86_64": {
      "url": "https://github.com/MiguelRumbo/Malacate-AI/releases/download/v9.9.9/Malacate_9.9.9_amd64.deb",
      "signature": "firma-de-mentira"
    }
  }
}"#;

pub struct GitHubDemo {
    git: Arc<dyn Git>,
    pulls: Mutex<Vec<PullDetalle>>,
}

fn de_git(error: ErrorGit) -> ErrorGitHub {
    ErrorGitHub::Git(error.0)
}

fn hace(horas: i64) -> i64 {
    nucleo::ahora() - horas * 3_600_000
}

fn comentario(autor: &str, texto: &str, horas: i64, clase: ClaseComentario) -> Comentario {
    Comentario { autor: autor.into(), texto: texto.into(), cuando: hace(horas), clase }
}

fn comprobacion(nombre: &str, estado: EstadoComprobacion) -> Comprobacion {
    Comprobacion { nombre: nombre.into(), grupo: Some("Comprobaciones".into()), estado }
}

fn pull(numero: u64, titulo: &str, rama: &str, motivos: Vec<MotivoPull>, horas: i64) -> Pull {
    let no_detiene = |m: &MotivoPull| matches!(m, MotivoPull::Omitidas(_) | MotivoPull::SinComprobaciones);
    Pull {
        numero,
        titulo: titulo.into(),
        autor: "ana-ejemplo".into(),
        rama: rama.into(),
        commit: format!("c{numero}"),
        base: "main".into(),
        estado: EstadoPull::Abierto,
        ajeno: false,
        movido: hace(horas),
        veredicto: VeredictoPull { listo: motivos.iter().all(no_detiene), motivos },
    }
}

fn detalle(pull: Pull, cuerpo: &str) -> PullDetalle {
    PullDetalle {
        pull,
        cuerpo: cuerpo.into(),
        comprobaciones: vec![
            comprobacion("Pruebas", EstadoComprobacion::Paso),
            comprobacion("La tienda compila", EstadoComprobacion::Paso),
        ],
        comentarios: vec![],
        archivos: vec![ArchivoPull { ruta: "correo/pedido.ts".into(), mas: 48, menos: 6 }],
        revisores: vec![],
    }
}

fn inventados() -> Vec<PullDetalle> {
    use EstadoComprobacion::*;
    use MotivoPull::{Fallo as Fallan, FaltaRevision, Omitidas};
    let mut correo = detalle(
        pull(42, "Correo de confirmación", "hilo/correo-del-pedido", vec![FaltaRevision], 3),
        "Al confirmarse el pago, el cliente recibe un correo con su pedido y el total con IVA. Hoy no recibe ningún aviso.",
    );
    correo.revisores.push("laura-ejemplo".into());
    correo.comentarios = vec![
        comentario(
            "laura-ejemplo",
            "¿El correo sale también cuando se paga por transferencia? Varios clientes pagan así.",
            2,
            ClaseComentario::Comentario,
        ),
        comentario(
            "laura-ejemplo",
            "Aquí falta el caso sin nombre.",
            1,
            ClaseComentario::EnLinea { ruta: "correo/pedido.ts".into(), linea: Some(18) },
        ),
    ];
    let mut envios = detalle(
        pull(41, "Envíos por zona", "hilo/envios-por-zona", vec![Fallan(vec!["Pruebas".into()])], 26),
        "El costo del envío depende de la zona del pedido.",
    );
    envios.comprobaciones[0].estado = Fallo;
    let omitida = Omitidas(vec!["Prueba en celular".into()]);
    let mut buscador =
        detalle(pull(40, "Buscar sin acentos", "buscar-sin-acentos", vec![omitida], 30), "«Cafe» encuentra «Café».");
    buscador.comprobaciones.push(comprobacion("Prueba en celular", Omitida));
    let mut carrito =
        detalle(pull(39, "Carrito que recuerda", "carrito", vec![], 24 * 5), "El carrito sigue ahí al volver.");
    carrito.pull.estado = EstadoPull::Unido;
    carrito.pull.veredicto.listo = false;
    vec![correo, envios, buscador, carrito]
}

impl GitHubDemo {
    pub fn nuevo(git: Arc<dyn Git>) -> Self {
        Self { git, pulls: Mutex::new(inventados()) }
    }

    fn con<T>(&self, numero: u64, usar: impl FnOnce(&mut PullDetalle) -> T) -> Result<T, ErrorGitHub> {
        let mut pulls = self.pulls.lock().unwrap_or_else(PoisonError::into_inner);
        pulls.iter_mut().find(|p| p.pull.numero == numero).map(usar).ok_or(ErrorGitHub::NoExiste)
    }
}

impl GitHub for GitHubDemo {
    fn repositorio(&self, _: &Path) -> Result<Repositorio, ErrorGitHub> {
        Ok(Repositorio {
            nombre: "ejemplo/tienda-ceiba".into(),
            publico: false,
            principal: "main".into(),
            puede_publicar: true,
        })
    }
    fn pulls(&self, _: &Path) -> Result<Vec<Pull>, ErrorGitHub> {
        let pulls = self.pulls.lock().unwrap_or_else(PoisonError::into_inner);
        let (abiertos, demas): (Vec<Pull>, _) =
            pulls.iter().map(|p| p.pull.clone()).partition(|p| p.estado == EstadoPull::Abierto);
        Ok(abiertos.into_iter().chain(demas).collect())
    }
    fn pull(&self, _: &Path, numero: u64) -> Result<PullDetalle, ErrorGitHub> {
        self.con(numero, |p| p.clone())
    }
    fn issues(&self, _: &Path) -> Result<Vec<Issue>, ErrorGitHub> {
        let uno = |numero, titulo: &str, horas| Issue {
            numero,
            titulo: titulo.into(),
            autor: "laura-ejemplo".into(),
            movido: hace(horas),
        };
        Ok(vec![uno(37, "El buscador no encuentra acentos", 20), uno(35, "Las fotos tardan en el celular", 50)])
    }
    fn issue(&self, carpeta: &Path, numero: u64) -> Result<IssueDetalle, ErrorGitHub> {
        let issue = self.issues(carpeta)?.into_iter().find(|i| i.numero == numero).ok_or(ErrorGitHub::NoExiste)?;
        let texto = "Me pasa a mí también, sobre todo con datos móviles.";
        Ok(IssueDetalle {
            cuerpo: format!("{}. Lo reportaron tres clientes esta semana.", issue.titulo),
            comentarios: vec![comentario("ana-ejemplo", texto, 10, ClaseComentario::Comentario)],
            issue,
        })
    }
    /// Lo que se ve es de verdad: la rama y los archivos de la copia. Publicar, no.
    fn salida(&self, copia: &Path) -> Result<Salida, ErrorGitHub> {
        let por_salir = self.git.por_salir(copia).map_err(de_git)?;
        let cambios = self.git.cambios(copia, por_salir.desde.as_deref()).map_err(de_git)?;
        let suyo = self.pulls(copia)?.into_iter().find(|p| p.rama == por_salir.rama && p.estado == EstadoPull::Abierto);
        Ok(Salida {
            repositorio: self.repositorio(copia)?,
            rama: por_salir.rama,
            commit: por_salir.commit,
            titulos: por_salir.titulos,
            total: por_salir.total,
            sin_guardar: por_salir.sin_guardar,
            cambios,
            con_secretos: vec![],
            pull: suyo.map(|p| p.numero),
        })
    }
    fn guardar(&self, copia: &Path, titulo: &str) -> Result<(), ErrorGitHub> {
        self.git.guardar(copia, titulo).map(drop).map_err(de_git)
    }
    fn publicar(&self, copia: &Path, commit: &str, nuevo: Option<NuevoPull>) -> Result<Option<u64>, ErrorGitHub> {
        let salida = self.salida(copia)?;
        if salida.sin_guardar > 0 {
            return Err(ErrorGitHub::SinGuardar);
        }
        if salida.commit != commit {
            return Err(ErrorGitHub::Cambio);
        }
        let Some(nuevo) = nuevo.filter(|_| salida.pull.is_none()) else { return Ok(salida.pull) };
        let mut pulls = self.pulls.lock().unwrap_or_else(PoisonError::into_inner);
        let numero = 40 + pulls.len() as u64;
        let motivos = if nuevo.borrador { vec![MotivoPull::Borrador] } else { vec![MotivoPull::SinComprobaciones] };
        let mut propio = detalle(pull(numero, &nuevo.titulo, &salida.rama, motivos, 0), &nuevo.cuerpo);
        propio.comprobaciones.clear();
        propio.archivos = salida
            .cambios
            .archivos
            .iter()
            .map(|c| ArchivoPull { ruta: c.ruta.clone(), mas: c.mas.unwrap_or(0), menos: c.menos.unwrap_or(0) })
            .collect();
        pulls.insert(0, propio);
        Ok(Some(numero))
    }
    /// Como si lo guardado ya estuviera publicado.
    fn en_el_servidor(&self, carpeta: &Path, _: &str) -> Result<Option<String>, ErrorGitHub> {
        self.git.por_salir(carpeta).map(|s| Some(s.commit)).map_err(de_git)
    }
    /// Aquí no hay servidor: se queda en lo que ya tiene el repositorio.
    fn traer(&self, carpeta: &Path, numero: u64) -> Result<String, ErrorGitHub> {
        if self.pull(carpeta, numero)?.pull.ajeno {
            return Err(ErrorGitHub::Ajeno);
        }
        self.git.por_salir(carpeta).map(|s| s.commit).map_err(de_git)
    }
    fn comentar(&self, _: &Path, numero: u64, texto: &str) -> Result<(), ErrorGitHub> {
        if texto.trim().is_empty() {
            return Err(ErrorGitHub::TextoVacio);
        }
        self.con(numero, |p| p.comentarios.push(comentario("tú", texto.trim(), 0, ClaseComentario::Comentario)))
    }
    fn pedir_revision(&self, _: &Path, numero: u64, quien: &str) -> Result<(), ErrorGitHub> {
        self.con(numero, |p| p.revisores.push(quien.trim().trim_start_matches('@').into()))
    }
    fn unir(&self, _: &Path, numero: u64, commit: &str) -> Result<(), ErrorGitHub> {
        self.con(numero, |p| {
            if p.pull.commit != commit {
                return Err(ErrorGitHub::Cambio);
            }
            p.pull.estado = EstadoPull::Unido;
            p.pull.veredicto = VeredictoPull::default();
            p.pull.movido = nucleo::ahora();
            Ok(())
        })?
    }
    /// Una versión inventada, para ver el aviso.
    fn ultima_version(&self) -> Result<Option<String>, ErrorGitHub> {
        Ok(Some(ULTIMA.into()))
    }
    /// No es un instalador: la firma no pasa.
    fn bajar_de_version(&self, _: &str, _: &str) -> Result<Vec<u8>, ErrorGitHub> {
        Ok(b"esto no es un instalador".to_vec())
    }
}
