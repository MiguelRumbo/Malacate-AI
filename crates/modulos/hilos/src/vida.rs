//! De que se abre un hilo hasta que se vacía su carpeta. Ver el ADR 0015.

use crate::encadenar::{Herencia, NoCrea};
use crate::repositorio::{en_marcha, sin_carpeta};
use crate::{Activos, Interno, papelera};
use contratos::avisos::Aviso;
use contratos::git::Creada;
use contratos::hilos::*;
use std::path::PathBuf;
use std::sync::{MutexGuard, PoisonError};

const LARGO_NOMBRE: usize = 40;
pub(crate) const LARGO_TITULO: usize = 120;
/// Los archivos que se guardan con una entrega.
pub(crate) const ARCHIVOS: usize = 100;

/// Un nombre que sirve de carpeta y de rama en cualquier sistema.
pub(crate) fn corto(texto: &str, si_no: &str) -> String {
    let mut nombre = String::new();
    for letra in texto.to_lowercase().chars() {
        let letra = match letra {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            otra if otra.is_ascii_alphanumeric() => otra,
            _ => '-',
        };
        if letra != '-' || !nombre.is_empty() && !nombre.ends_with('-') {
            nombre.push(letra);
        }
    }
    nombre.truncate(LARGO_NOMBRE);
    let nombre = nombre.trim_end_matches('-');
    if nombre.is_empty() { si_no.into() } else { nombre.into() }
}

/// Como lo diría una IA que contesta con texto.
pub(crate) fn redactado(d: &Dictamen) -> String {
    let hallazgos: String = d.hallazgos.iter().map(|h| format!("- {h}\n")).collect();
    format!("{hallazgos}\nVEREDICTO: {}\n", if d.bien { "BIEN" } else { "CORREGIR" })
}

/// La última respuesta: su dictamen, o lo que dijo la IA después de su última acción.
pub(crate) fn resumen(eventos: &[Evento]) -> String {
    let ultimo = eventos.iter().map(|e| e.turno).max();
    let dictamen = eventos.iter().rev().filter(|e| Some(e.turno) == ultimo).find_map(|e| match &e.contenido {
        Contenido::Dictamen(d) => Some(redactado(d)),
        _ => None,
    });
    if let Some(dictamen) = dictamen {
        return dictamen;
    }
    let texto = |e: &Evento| matches!(e.contenido, Contenido::Texto(_));
    let Some(fin) = eventos.iter().rposition(texto) else { return String::new() };
    let suelto = |e: &Evento| {
        !texto(e) && !matches!(e.contenido, Contenido::Consumo(_) | Contenido::Uso(_) | Contenido::Contexto { .. })
    };
    let inicio = eventos[..fin].iter().rposition(suelto).map_or(0, |n| n + 1);
    let trozo = |e: &Evento| match &e.contenido {
        Contenido::Texto(t) => Some(t.clone()),
        _ => None,
    };
    eventos[inicio..=fin].iter().filter_map(trozo).collect()
}

pub(crate) fn titulo(texto: &str) -> String {
    texto.trim().chars().take(LARGO_TITULO).collect()
}

impl Interno {
    pub(crate) fn en_papelera(&self, hilo: i64) -> PathBuf {
        papelera(&self.servicios.copias).join(hilo.to_string())
    }

    pub(crate) fn situar(&self, hilo: i64, situacion: Situacion) -> Result<Hilo, ErrorHilos> {
        let hilo = self.repo.situar(hilo, situacion)?;
        self.anunciar(Aviso::Hilo(hilo.clone()));
        Ok(hilo)
    }

    /// La copia y el hilo, sin mensajes. Si algo falla después de crear la copia, queda en «Trabajo» para retomarla.
    pub(crate) fn crear(&self, proyecto: i64, nuevo: &Nuevo, de: Option<&Herencia>) -> Result<(i64, Creada), NoCrea> {
        let titulo = titulo(&nuevo.titulo);
        if titulo.is_empty() {
            return Err(ErrorHilos::TextoVacio.into());
        }
        self.revisar(proyecto, &nuevo.envio)?;
        let proyecto = self.proyecto(proyecto)?;
        self.comprobar(&proyecto, nuevo.envio.modo, nuevo.envio.ia)?;
        let principal = self.repo.abrir_hilo(proyecto.id, "")?;
        let mut carpeta = self.carpeta(&principal, &proyecto).map_err(de_motivo)?;
        if let Some(pedido) = &nuevo.repositorio {
            // Viene de la pantalla: solo vale uno del proyecto, y sin que se haya vuelto un enlace.
            let suyo =
                proyecto.repositorios().any(|r| r == pedido) && nucleo::ruta_real(pedido).is_ok_and(|r| r == *pedido);
            carpeta = suyo.then(|| pedido.clone()).ok_or_else(|| {
                ErrorHilos::CopiaInvalida("Ese repositorio ya no es de este proyecto o cambió de lugar".into())
            })?;
        }
        let lugar = self.servicios.copias.join(corto(&proyecto.nombre, "proyecto"));
        let nombre = corto(&titulo, "hilo");
        let creada = match de {
            Some(de) => self.heredar(&carpeta, &lugar, &nombre, de)?,
            None => {
                let creada = self.servicios.git.crear(&carpeta, &lugar, &nombre, nuevo.desde.as_deref());
                creada.map_err(|e| ErrorHilos::Git(e.0))?
            }
        };
        // `crear` ya comprobó que la ruta se puede escribir como texto.
        let hilo = self.repo.abrir_hilo(proyecto.id, &creada.carpeta.to_string_lossy())?;
        // El código de un pull request es de otra persona: nada suyo corre solo.
        if nuevo.pull.is_none() {
            self.repo.por_preparar(hilo.id)?;
        }
        if let Some(agente) = nuevo.agente {
            self.repo.poner_agente(hilo.id, agente)?;
        }
        if nuevo.ciego {
            // Antes del primer aviso.
            self.repo.cegar(hilo.id, nuevo.ensaya.as_deref())?;
            self.ciegos().insert(hilo.id, hilo.proyecto);
        }
        let hilo = self.repo.nombrar(hilo.id, &titulo, &creada.desde)?;
        let id = hilo.id;
        self.anunciar(Aviso::Hilo(hilo));
        Ok((id, creada))
    }

    /// Trabaja, espera o tiene un mensaje por salir.
    pub(crate) fn ocupado(&self, activos: &Activos, hilo: &Hilo) -> Result<bool, ErrorHilos> {
        // La cola antes que el estado: al salir un mensaje deja una y cambia el otro (L-0015).
        let en_cola = !self.repo.cola(hilo.id)?.is_empty();
        // Listo y sin cola ya acabó, aunque su hilo del sistema todavía no se haya despedido.
        Ok(match self.repo.hilo(hilo.id)?.estado {
            Estado::Listo => en_cola,
            ref otro => en_marcha(otro) || activos.contains_key(&hilo.id),
        })
    }

    pub(crate) fn sin_ayudantes_trabajando(&self, activos: &Activos, padre: i64) -> Result<(), ErrorHilos> {
        for ayudante in self.repo.ayudantes(padre)? {
            if self.ocupado(activos, &ayudante)? {
                return Err(ErrorHilos::Ocupado);
            }
        }
        Ok(())
    }

    /// Con el candado puesto ningún turno empieza. Falla si es el principal, si trabaja o si tiene un mensaje por salir.
    fn quieto(&self, hilo: i64) -> Result<(MutexGuard<'_, Activos>, Hilo), ErrorHilos> {
        let activos = self.activos();
        // La cola antes que el estado: un mensaje que sale entre las dos lecturas ya se ve en el estado.
        let hay_cola = !self.repo.cola(hilo)?.is_empty();
        let mut datos = self.repo.hilo(hilo)?;
        if datos.copia.is_none() && datos.padre.is_none() {
            return Err(ErrorHilos::EsPrincipal);
        }
        datos.estado = self.reparar(&activos, hilo)?;
        let ocupado = match datos.estado {
            Estado::Listo => hay_cola,
            _ => self.ocupado(&activos, &datos)?,
        };
        if ocupado {
            return Err(ErrorHilos::Ocupado);
        }
        Ok((activos, datos))
    }

    pub(crate) fn terminar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        if self.repo.hilo(hilo)?.padre.is_some() {
            return Err(ErrorHilos::EsAyudante);
        }
        // Comparar los archivos puede tardar: el candado se suelta mientras tanto.
        let datos = self.quieto(hilo)?.1;
        if sin_carpeta(datos.situacion) {
            return Err(ErrorHilos::EnPapelera);
        }
        let ia = self.repo.ultima_ia(hilo)?.ok_or(ErrorHilos::NadaQueEntregar)?;
        let copia = datos.copia.unwrap_or_default();
        let desde = self.repo.desde(hilo)?;
        let cambiados = desde.and_then(|desde| self.servicios.git.cambiados(&copia, &desde).ok());
        let rama = self.servicios.git.estado(&copia).ok().flatten().and_then(|e| e.rama);
        let nombre = || copia.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let entrega = Entrega {
            hilo,
            titulo: datos.titulo.or_else(|| rama.clone()).unwrap_or_else(nombre),
            ia,
            resumen: resumen(&self.repo.historia(hilo, None, 500)?),
            total: cambiados.as_ref().map(|c| c.len() as u32),
            archivos: cambiados.unwrap_or_default().into_iter().take(ARCHIVOS).collect(),
            rama,
        };
        let _activos = self.quieto(hilo)?.0;
        let principal = self.repo.abrir_hilo(datos.proyecto, "")?.id;
        if let Some(evento) = self.repo.entregar(principal, entrega)? {
            self.publicar(principal, vec![evento], None);
            self.anunciar(Aviso::Hilo(self.repo.hilo(hilo)?));
        }
        Ok(())
    }

    pub(crate) fn juntar(&self, hilo: i64) -> Result<contratos::git::Juntada, ErrorHilos> {
        // Con el candado puesto ninguna IA empieza a escribir a medio juntar.
        let (activos, datos) = self.quieto(hilo)?;
        if datos.padre.is_some() {
            return Err(ErrorHilos::EsAyudante);
        }
        if sin_carpeta(datos.situacion) {
            return Err(ErrorHilos::EnPapelera);
        }
        self.sin_ayudantes_trabajando(&activos, hilo)?;
        let principal = self.repo.abrir_hilo(datos.proyecto, "")?;
        if self.ocupado(&activos, &principal)? {
            return Err(ErrorHilos::Ocupado);
        }
        let proyecto = self.proyecto(datos.proyecto)?;
        let copia = datos.copia.unwrap_or_default();
        let destino = self.repo_de(&proyecto, &copia);
        let destino = destino.ok_or_else(|| ErrorHilos::CopiaInvalida("Ya no es una copia de este proyecto".into()))?;
        let nombre = || copia.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let titulo = datos.titulo.unwrap_or_else(nombre);
        let juntada = self.servicios.git.juntar(destino, &copia, &titulo).map_err(|e| ErrorHilos::Git(e.0))?;
        if juntada.choca.is_empty() {
            self.calificar(hilo, true);
        }
        Ok(juntada)
    }

    pub(crate) fn renombrar(&self, hilo: i64, nombre: &str) -> Result<(), ErrorHilos> {
        let nombre = titulo(nombre);
        if nombre.is_empty() {
            return Err(ErrorHilos::TextoVacio);
        }
        let datos = self.repo.hilo(hilo)?;
        if datos.copia.is_none() {
            return Err(ErrorHilos::EsPrincipal);
        }
        if datos.padre.is_some() {
            return Err(ErrorHilos::EsAyudante);
        }
        let nombrado = self.repo.renombrar(hilo, &nombre)?;
        self.anunciar(Aviso::Hilo(nombrado));
        Ok(())
    }

    pub(crate) fn archivar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        let (activos, datos) = self.quieto(hilo)?;
        if sin_carpeta(datos.situacion) {
            return Err(ErrorHilos::EnPapelera);
        }
        self.sin_ayudantes_trabajando(&activos, hilo)?;
        self.situar(hilo, Situacion::Archivado).map(drop)
    }

    /// Si es un ayudante que trabaja en la carpeta de su padre.
    pub(crate) fn comparte_carpeta(&self, hilo: &Hilo) -> Result<bool, ErrorHilos> {
        let Some(padre) = hilo.padre else { return Ok(false) };
        Ok(self.repo.hilo(padre)?.copia == hilo.copia)
    }

    pub(crate) fn mudanza(&self) -> MutexGuard<'_, ()> {
        self.mudanza.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Primero se anota y luego se mueve: si la app muere en medio, `restaurar` y `vaciar` ven dónde quedó.
    pub(crate) fn borrar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        let _mudanza = self.mudanza();
        if self.repo.hilo(hilo)?.situacion == Situacion::Traido {
            return self.quitar_traida(hilo);
        }
        // Mover la carpeta de su padre, nunca.
        if self.comparte_carpeta(&self.repo.hilo(hilo)?)? {
            return Err(ErrorHilos::EsAyudante);
        }
        let datos = {
            let (activos, datos) = self.quieto(hilo)?;
            if sin_carpeta(datos.situacion) {
                return Err(ErrorHilos::EnPapelera);
            }
            self.sin_ayudantes_trabajando(&activos, hilo)?;
            self.situar(hilo, Situacion::EnPapelera)?;
            datos
        };
        self.tirar(&datos).inspect_err(|_| {
            let _ = self.situar(hilo, datos.situacion);
        })
    }

    /// Lleva la carpeta a la papelera, si no estaba ya.
    fn tirar(&self, hilo: &Hilo) -> Result<(), ErrorHilos> {
        let proyecto = self.proyecto(hilo.proyecto)?;
        let destino = self.en_papelera(hilo.id);
        if self.repo_de(&proyecto, &destino).is_some() {
            return Ok(());
        }
        let copia = self.carpeta(hilo, &proyecto).map_err(de_motivo)?;
        let repo = self.repo_de(&proyecto, &copia).unwrap_or(&proyecto.carpeta);
        self.servicios.git.mover(repo, &copia, &destino).map_err(|e| ErrorHilos::Git(e.0))
    }

    pub(crate) fn restaurar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        let _mudanza = self.mudanza();
        let datos = self.repo.hilo(hilo)?;
        match datos.situacion {
            Situacion::Abierto => return Ok(()),
            Situacion::Vaciado | Situacion::Traido => return Err(ErrorHilos::NoExiste),
            Situacion::Terminado | Situacion::Archivado => {}
            Situacion::EnPapelera => {
                let proyecto = self.proyecto(datos.proyecto)?;
                let (git, guardada) = (&self.servicios.git, self.en_papelera(hilo));
                if let Some(repo) = self.repo_de(&proyecto, &guardada) {
                    let copia = datos.copia.unwrap_or_default();
                    git.mover(repo, &guardada, &copia).map_err(|e| ErrorHilos::Git(e.0))?;
                } else {
                    self.carpeta(&datos, &proyecto).map_err(de_motivo)?;
                }
            }
        }
        self.situar(hilo, Situacion::Abierto).map(drop)
    }

    pub(crate) fn vaciar(&self, hilo: i64) -> Result<(), ErrorHilos> {
        let _mudanza = self.mudanza();
        let datos = self.repo.hilo(hilo)?;
        if datos.situacion != Situacion::EnPapelera {
            return Err(ErrorHilos::FueraDePapelera);
        }
        self.sin_ayudantes_trabajando(&self.activos(), hilo)?;
        let guardada = self.en_papelera(hilo);
        let proyecto = self.proyecto(datos.proyecto)?;
        let sin_mover = datos.copia.as_ref().and_then(|c| self.repo_de(&proyecto, c));
        let repo = sin_mover.or_else(|| self.repo_de(&proyecto, &guardada)).unwrap_or(&proyecto.carpeta);
        // Si ya no está en ningún lado, solo falta anotarlo.
        if guardada.symlink_metadata().is_ok() || sin_mover.is_some() {
            self.tirar(&datos)?;
            let papelera = papelera(&self.servicios.copias);
            self.servicios.git.eliminar(repo, &guardada, &papelera).map_err(|e| ErrorHilos::Git(e.0))?;
        }
        let _ = self.servicios.git.soltar_marcas(repo, &self.repo.olvidar_puntos(hilo)?);
        self.situar(hilo, Situacion::Vaciado).map(drop)
    }
}

pub(crate) fn de_motivo(motivo: Motivo) -> ErrorHilos {
    match motivo {
        Motivo::Error(detalle) => ErrorHilos::CopiaInvalida(detalle),
        otro => ErrorHilos::Base(format!("{otro:?}")),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_31_el_titulo_sirve_de_carpeta_y_de_rama() {
        for (titulo, nombre) in [
            ("Pago con tarjeta", "pago-con-tarjeta"),
            ("  ¿Añadir  «búsqueda» rápida?  ", "anadir-busqueda-rapida"),
            ("../../etc", "etc"),
            ("--force", "force"),
            ("日本語", "hilo"),
            ("Un título muy largo que no cabe en cuarenta letras", "un-titulo-muy-largo-que-no-cabe-en-cuare"),
        ] {
            assert_eq!(corto(titulo, "hilo"), nombre);
        }
    }

    #[test]
    fn rf_34_el_resumen_es_la_ultima_respuesta() {
        let evento = |contenido| Evento { numero: 1, turno: 1, cuando: 1, contenido };
        let texto = |t: &str| evento(Contenido::Texto(t.into()));
        let accion = evento(Contenido::AccionTermina { id: "1".into(), bien: true, salida: "s".into() });
        let medida = evento(Contenido::Contexto { usados: 1, ventana: None });
        let fin = evento(Contenido::Fin);
        assert_eq!(resumen(&[texto("voy"), accion.clone(), texto("Lis"), medida, texto("to"), fin.clone()]), "Listo");
        assert_eq!(resumen(&[texto("Listo"), accion, fin.clone()]), "Listo");
        assert_eq!(resumen(&[fin]), "");
    }
}
