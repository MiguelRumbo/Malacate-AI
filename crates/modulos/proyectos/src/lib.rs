//! Qué carpetas son proyectos y qué reglas tiene cada uno.

mod repositorio;

use contratos::avisos::Aviso;
use contratos::balanceador::Balance;
use contratos::motores::Ia;
use contratos::permisos::Modo;
use contratos::proyectos::{
    AbrirHilos, ErrorProyectos, MANUAL_MAXIMO, PREPARAR_MAXIMO, Proyecto, Proyectos, Reglas, Relevo,
};
use contratos::reparto::{Regla, de_fabrica};
use nucleo::{Avisos, Base, ErrorBase, carpeta_de_trabajo};
use std::path::{Path, PathBuf};

pub struct ModuloProyectos {
    base: Base,
    avisos: Avisos,
    casa: PathBuf,
}

impl ModuloProyectos {
    /// `casa` es la carpeta personal: ni ella ni una que la contenga puede ser proyecto.
    pub fn abrir(base: Base, avisos: Avisos, casa: &Path) -> Result<Self, ErrorProyectos> {
        let casa =
            nucleo::ruta_real(casa).map_err(|e| invalida(format!("No pude revisar tu carpeta personal: {e}")))?;
        repositorio::migrar(&base).map_err(de_base)?;
        Ok(Self { base, avisos, casa })
    }

    fn carpeta_valida(&self, carpeta: &Path) -> Result<String, ErrorProyectos> {
        let real = carpeta_de_trabajo(carpeta, &self.casa).map_err(invalida)?;
        Ok(real.to_string_lossy().into_owned())
    }

    fn anunciar(&self, proyecto: Proyecto) -> Result<Proyecto, ErrorProyectos> {
        self.avisos.publicar(Aviso::Proyecto(proyecto.clone()));
        Ok(proyecto)
    }
}

impl Proyectos for ModuloProyectos {
    fn registrar(&self, carpeta: &Path, nombre: &str, ia: Ia) -> Result<Proyecto, ErrorProyectos> {
        let nombre = nombre.trim();
        if nombre.is_empty() {
            return Err(ErrorProyectos::NombreVacio);
        }
        let carpeta = self.carpeta_valida(carpeta)?;
        let reglas = Reglas {
            ias: vec![ia],
            modo: Modo::Auto,
            relevo: Relevo::default(),
            reparto: de_fabrica(),
            hilos: AbrirHilos::Solo,
            manual: String::new(),
            preparar: String::new(),
            balance: Balance::default(),
        };
        let proyecto = repositorio::insertar(&self.base, nombre, &carpeta, &reglas)
            .map_err(de_base)?
            .map_err(|proyecto| ErrorProyectos::CarpetaEnUso { proyecto })?;
        self.anunciar(proyecto)
    }

    fn listar(&self) -> Result<Vec<Proyecto>, ErrorProyectos> {
        repositorio::listar(&self.base).map_err(de_base)
    }

    fn obtener(&self, id: i64) -> Result<Proyecto, ErrorProyectos> {
        repositorio::obtener(&self.base, id).map_err(de_base)?.ok_or(ErrorProyectos::NoExiste)
    }

    fn agregar_repositorio(&self, id: i64, carpeta: &Path) -> Result<Proyecto, ErrorProyectos> {
        let carpeta = self.carpeta_valida(carpeta)?;
        let proyecto = repositorio::agregar(&self.base, id, &carpeta)
            .map_err(de_base)?
            .ok_or(ErrorProyectos::NoExiste)?
            .map_err(|proyecto| ErrorProyectos::CarpetaEnUso { proyecto })?;
        self.anunciar(proyecto)
    }

    fn quitar_repositorio(&self, id: i64, carpeta: &Path) -> Result<Proyecto, ErrorProyectos> {
        if self.obtener(id)?.carpeta == carpeta {
            return Err(ErrorProyectos::EsPrincipal);
        }
        let proyecto = repositorio::quitar(&self.base, id, &carpeta.to_string_lossy()).map_err(de_base)?;
        self.anunciar(proyecto.ok_or(ErrorProyectos::NoExiste)?)
    }

    fn sugerir_preparar(&self, id: i64) -> Result<Option<String>, ErrorProyectos> {
        let carpeta = self.obtener(id)?.carpeta;
        let ordenes: Vec<&str> = [
            ("package-lock.json", "npm ci --ignore-scripts"),
            ("pnpm-lock.yaml", "pnpm install --frozen-lockfile --ignore-scripts"),
            ("yarn.lock", "yarn install --frozen-lockfile"),
            ("bun.lock", "bun install --frozen-lockfile --ignore-scripts"),
            ("uv.lock", "uv sync"),
            ("poetry.lock", "poetry install"),
            ("composer.lock", "composer install"),
            ("Gemfile.lock", "bundle install"),
        ]
        .into_iter()
        .filter_map(|(archivo, orden)| carpeta.join(archivo).is_file().then_some(orden))
        .collect();
        Ok((!ordenes.is_empty()).then(|| ordenes.join(" && ")))
    }

    fn cambiar_reglas(&self, id: i64, reglas: Reglas) -> Result<Proyecto, ErrorProyectos> {
        let regla = |motivo: &str| Err(ErrorProyectos::ReglaInvalida(motivo.into()));
        if reglas.ias.is_empty() {
            return regla("El proyecto necesita al menos una IA.");
        }
        if reglas.ias.iter().enumerate().any(|(i, ia)| reglas.ias[..i].contains(ia)) {
            return regla("Hay una IA repetida en la lista.");
        }
        if reglas.manual.chars().count() > MANUAL_MAXIMO {
            return regla("Lo que agregas para las IAs es demasiado largo: el tope es de 4 000 caracteres.");
        }
        if reglas.preparar.chars().count() > PREPARAR_MAXIMO || reglas.preparar.contains(['\n', '\r']) {
            return regla("El comando que prepara la copia va en una línea de hasta 500 caracteres.");
        }
        revisar_reparto(&reglas.reparto).map_err(ErrorProyectos::ReglaInvalida)?;
        let proyecto =
            repositorio::guardar_reglas(&self.base, id, &reglas).map_err(de_base)?.ok_or(ErrorProyectos::NoExiste)?;
        self.anunciar(proyecto)
    }

    fn cambiar_reparto(&self, id: i64, cambio: &mut dyn FnMut(&mut Vec<Regla>)) -> Result<(), ErrorProyectos> {
        let mut revisado = |reparto: &mut Vec<Regla>| {
            cambio(reparto);
            revisar_reparto(reparto)
        };
        let hecho = repositorio::cambiar_reparto(&self.base, id, &mut revisado).map_err(de_base)?;
        let cambiado = hecho.ok_or(ErrorProyectos::NoExiste)?.map_err(ErrorProyectos::ReglaInvalida)?;
        cambiado.map_or(Ok(()), |proyecto| self.anunciar(proyecto).map(|_| ()))
    }
}

/// El reparto llega de la pantalla: se revisa entero antes de guardar.
fn revisar_reparto(reparto: &[Regla]) -> Result<(), String> {
    if reparto.len() > 50 {
        return Err("Son demasiadas reglas de reparto: el tope es 50.".into());
    }
    let corto = |valor: &Option<String>| valor.as_ref().is_none_or(|v| !v.trim().is_empty() && v.chars().count() <= 60);
    for (i, regla) in reparto.iter().enumerate() {
        if reparto[..i].iter().any(|otra| otra.id == regla.id) {
            return Err("Hay dos reglas con el mismo número.".into());
        }
        if regla.texto.trim().is_empty() || regla.texto.chars().count() > 300 {
            return Err("El texto de cada regla debe tener entre 1 y 300 caracteres.".into());
        }
        if !regla.tareas.is_empty() && regla.usa.is_empty() && !regla.otra_empresa {
            return Err(format!("La regla «{}» no dice a quién usar: no elige ninguna IA.", regla.texto));
        }
        for (j, preferencia) in regla.usa.iter().enumerate() {
            if !corto(&preferencia.modelo) {
                return Err("El nombre del modelo debe tener entre 1 y 60 caracteres, o quedar sin poner.".into());
            }
            if !corto(&preferencia.esfuerzo) {
                return Err("El esfuerzo debe tener entre 1 y 60 caracteres, o quedar sin poner.".into());
            }
            let modelo = |p: &Option<String>| p.as_deref().map(str::to_lowercase);
            if regla.usa[..j].iter().any(|p| p.ia == preferencia.ia && modelo(&p.modelo) == modelo(&preferencia.modelo))
            {
                return Err(format!("La regla «{}» repite una IA con el mismo modelo.", regla.texto));
            }
        }
    }
    Ok(())
}

fn invalida(motivo: impl Into<String>) -> ErrorProyectos {
    ErrorProyectos::CarpetaInvalida(motivo.into())
}

fn de_base(error: ErrorBase) -> ErrorProyectos {
    ErrorProyectos::Base(error.to_string())
}
