//! De la contraseña maestra al archivo cifrado. Todo va en un solo bloque: por fuera no se ve ni cuántas hay.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use contratos::credenciales::{ErrorCredenciales, Secreto};
use std::hint::black_box;

const MARCA: &[u8; 16] = b"MALACATE-BANCO-1";
const SAL: usize = 16;
const NUMERO: usize = 24;
const CABEZA: usize = MARCA.len() + SAL;
/// En KB: 64 MB por intento. Son parte del formato 1: cambiarlos pide otra marca.
const MEMORIA: u32 = 64 * 1024;
const VUELTAS: u32 = 3;

pub type Sal = [u8; SAL];

/// La llave ya calculada. Se borra sola al soltarla.
pub struct Llave(XChaCha20Poly1305);

fn azar<const N: usize>() -> Result<[u8; N], ErrorCredenciales> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| ErrorCredenciales::Banco("el sistema no dio números al azar".into()))?;
    Ok(bytes)
}

pub fn sal() -> Result<Sal, ErrorCredenciales> {
    azar()
}

/// Un número al azar, para nombrar.
pub fn nombre() -> Result<String, ErrorCredenciales> {
    Ok(azar::<16>()?.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn llave(maestra: &Secreto, sal: &Sal) -> Result<Llave, ErrorCredenciales> {
    let fallo = |_| ErrorCredenciales::Banco("no se pudo calcular la llave".into());
    let medidas = Params::new(MEMORIA, VUELTAS, 1, Some(32)).map_err(fallo)?;
    let mut bytes = [0; 32];
    let hecho = Argon2::new(Algorithm::Argon2id, Version::V0x13, medidas)
        .hash_password_into(maestra.leer().as_bytes(), sal, &mut bytes)
        .map_err(fallo);
    let llave = Llave(XChaCha20Poly1305::new(&bytes.into()));
    bytes.fill(0);
    black_box(&bytes);
    hecho.map(|()| llave)
}

/// Marca, sal, número y lo cifrado. La marca y la sal van atadas: si alguien las cambia, no abre.
pub fn sellar(llave: &Llave, sal: &Sal, claro: &[u8]) -> Result<Vec<u8>, ErrorCredenciales> {
    let mut archivo = [MARCA.as_slice(), sal].concat();
    let numero = azar::<NUMERO>()?;
    let cifrado = llave.0.encrypt(&XNonce::from(numero), Payload { msg: claro, aad: &archivo });
    let cifrado = cifrado.map_err(|_| ErrorCredenciales::Banco("no se pudo cifrar".into()))?;
    archivo.extend(numero);
    archivo.extend(cifrado);
    Ok(archivo)
}

pub fn sal_de(archivo: &[u8]) -> Result<Sal, ErrorCredenciales> {
    let resto = archivo.strip_prefix(MARCA).filter(|r| r.len() > SAL + NUMERO);
    resto.and_then(|r| r[..SAL].try_into().ok()).ok_or(ErrorCredenciales::BancoDanado)
}

/// `None`: otra contraseña, o el archivo cambió. No se puede saber cuál.
pub fn abrir(llave: &Llave, archivo: &[u8]) -> Option<Vec<u8>> {
    let (cabeza, resto) = archivo.split_at_checked(CABEZA)?;
    let (numero, cifrado) = resto.split_at_checked(NUMERO)?;
    let numero = XNonce::from(<[u8; NUMERO]>::try_from(numero).ok()?);
    llave.0.decrypt(&numero, Payload { msg: cifrado, aad: cabeza }).ok()
}
