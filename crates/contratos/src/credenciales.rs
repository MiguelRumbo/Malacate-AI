//! Contrato de `credenciales`, versión 0.1.0. El banco de contraseñas que ninguna IA ve (ADR 0032).

use serde::{Deserialize, Serialize};
use std::fmt;
use std::hint::black_box;

/// Una contraseña. No se puede imprimir ni guardar por descuido, y se borra de la memoria al soltarla.
#[derive(Deserialize, PartialEq, Eq)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Secreto(String);

impl Secreto {
    pub fn nuevo(texto: String) -> Self {
        Self(texto)
    }

    /// Quien lo lee responde por él.
    pub fn leer(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secreto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(secreto)")
    }
}

impl Drop for Secreto {
    fn drop(&mut self) {
        let mut bytes = std::mem::take(&mut self.0).into_bytes();
        bytes.fill(0);
        // Sin esto, el compilador puede quitar un borrado que nadie vuelve a leer.
        black_box(&bytes);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum EstadoBanco {
    /// La persona no lo ha creado: para Malacate no existe.
    SinCrear,
    Cerrado,
    Abierto,
}

/// Lo que se enseña. La contraseña nunca vuelve a salir hacia la pantalla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Credencial {
    pub id: String,
    /// `ejemplo.com` o `localhost:3000`. Vale solo para ese sitio exacto.
    pub sitio: String,
    pub usuario: String,
    pub nota: String,
    /// Milisegundos Unix.
    pub cambiada: i64,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct PorGuardar {
    /// `None`: es nueva.
    pub id: Option<String>,
    pub sitio: String,
    pub usuario: String,
    pub nota: String,
    /// `None` al editar: se queda la que tenía.
    pub clave: Option<Secreto>,
}

/// Con qué entrar. Se entrega una vez.
#[derive(Debug, PartialEq, Eq)]
pub struct Entrada {
    pub usuario: String,
    pub clave: Secreto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", content = "dato")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub enum ErrorCredenciales {
    SinCrear,
    YaExiste,
    BancoCerrado,
    /// La contraseña maestra no abre el banco.
    NoAbre,
    /// Menos de 12 letras, o casi todas iguales.
    MaestraDebil,
    /// El archivo cambió por fuera o es de una versión más nueva.
    BancoDanado,
    SitioInvalido,
    /// Bancos, casas de bolsa y criptomonedas: ahí entra la persona.
    SitioDeDinero,
    /// La credencial es de otro sitio.
    OtroSitio,
    FaltaClave,
    CampoLargo,
    NoEsta,
    /// La página ya no espera esa respuesta.
    YaNoEspera,
    Banco(String),
}

pub trait Credenciales: Send + Sync {
    fn estado(&self) -> EstadoBanco;
    fn crear(&self, maestra: Secreto) -> Result<(), ErrorCredenciales>;
    /// Tarda a propósito: así probar muchas cuesta.
    fn abrir(&self, maestra: Secreto) -> Result<(), ErrorCredenciales>;
    fn cerrar(&self);
    fn cambiar_maestra(&self, vieja: Secreto, nueva: Secreto) -> Result<(), ErrorCredenciales>;
    fn lista(&self) -> Result<Vec<Credencial>, ErrorCredenciales>;
    /// `sitio` ya viene como lo escribe `navegador`.
    fn guardar(&self, una: PorGuardar) -> Result<Credencial, ErrorCredenciales>;
    fn borrar(&self, id: &str) -> Result<(), ErrorCredenciales>;
    /// Para quien olvidó la maestra: se empieza de nuevo.
    fn borrar_todo(&self) -> Result<(), ErrorCredenciales>;
    /// Ahí no se usa el banco.
    fn es_de_dinero(&self, sitio: &str) -> bool;
    /// La persona eligió con cuál entra ese hilo a ese sitio. Vale una vez y por poco tiempo.
    fn elegir(&self, hilo: i64, sitio: &str, id: &str) -> Result<(), ErrorCredenciales>;
    fn olvidar_eleccion(&self, hilo: i64);
    /// `None`: la persona no eligió ninguna para ese hilo y ese sitio.
    fn tomar(&self, hilo: i64, sitio: &str) -> Option<Entrada>;
}
