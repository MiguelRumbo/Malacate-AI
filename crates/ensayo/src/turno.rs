//! Lleva un turno de principio a fin y contesta los permisos como lo hará la app.

use contratos::motores::*;
use contratos::permisos::{Accion, Veredicto};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq)]
pub enum Cierre {
    Termino,
    Limite(String),
    Error(String),
}

#[derive(Debug)]
pub struct Turno {
    pub ia: Ia,
    pub cierre: Cierre,
    pub sesion: Option<String>,
    pub texto: String,
    pub permisos: Vec<(Accion, Veredicto)>,
    pub consumos: Vec<Consumo>,
    pub contexto: Option<(u64, Option<u64>)>,
    pub duracion: Duration,
    pub primer_texto: Option<Duration>,
}

/// Lo que en la app esperaría a la persona, aquí se niega: nadie lo aprobó.
pub fn correr(motor: &dyn Motor, pedido: Pedido, limite: Duration) -> Turno {
    let inicio = Instant::now();
    let (modo, carpeta) = (pedido.modo, pedido.carpeta.clone());
    let mut turno = Turno {
        ia: motor.ia(),
        cierre: Cierre::Error(String::new()),
        sesion: None,
        texto: String::new(),
        permisos: Vec::new(),
        consumos: Vec::new(),
        contexto: None,
        duracion: Duration::ZERO,
        primer_texto: None,
    };
    turno.cierre = (|| -> Result<Cierre, ErrorMotor> {
        let mut sesion = motor.iniciar(pedido)?;
        loop {
            let falta = limite.saturating_sub(inicio.elapsed());
            if falta.is_zero() {
                let detenido = Cierre::Error(format!("Pasó de {} s y lo detuve", limite.as_secs()));
                let _ = sesion.interrumpir();
                // Se le da tiempo de cerrar sus comandos y decir cuánto consumió.
                let hasta = Instant::now() + Duration::from_secs(10);
                while let Ok(evento) = sesion.siguiente(hasta.saturating_duration_since(Instant::now())) {
                    match evento {
                        Some(EventoMotor::Consumo(consumo)) => turno.consumos.push(consumo),
                        Some(evento) if !evento.termina() => {}
                        _ => break,
                    }
                }
                return Ok(detenido);
            }
            let evento = sesion.siguiente(falta)?;
            turno.duracion = inicio.elapsed();
            match evento {
                Some(EventoMotor::Sesion(id)) => turno.sesion = Some(id),
                Some(EventoMotor::Texto(texto)) => {
                    turno.primer_texto.get_or_insert(inicio.elapsed());
                    turno.texto.push_str(&texto);
                }
                Some(EventoMotor::Permiso(solicitud)) => {
                    let veredicto = permisos::evaluar(modo, &solicitud.accion, &carpeta);
                    let decision = match &veredicto {
                        Veredicto::Permitir => Decision::Permitir,
                        Veredicto::Preguntar { motivo, .. } | Veredicto::Negar { motivo } => Decision::Negar {
                            motivo: format!("No autorizado: {motivo}. No busques otra forma de hacerlo."),
                        },
                    };
                    turno.permisos.push((solicitud.accion, veredicto));
                    match sesion.responder(&solicitud.id, decision) {
                        Err(ErrorMotor::PermisoVencido) => {}
                        otra => otra?,
                    }
                }
                Some(EventoMotor::Consumo(consumo)) => turno.consumos.push(consumo),
                Some(EventoMotor::Contexto { usados, ventana }) => turno.contexto = Some((usados, ventana)),
                Some(EventoMotor::Limite { detalle, .. }) => return Ok(Cierre::Limite(detalle)),
                Some(EventoMotor::Error(detalle)) => return Ok(Cierre::Error(detalle)),
                Some(EventoMotor::Fin) => return Ok(Cierre::Termino),
                // El texto llega a pedazos: solo una acción separa dos respuestas.
                Some(EventoMotor::AccionInicia { .. }) => turno.texto.push('\n'),
                Some(
                    EventoMotor::AccionTermina { .. }
                    | EventoMotor::Cuota(_)
                    | EventoMotor::Uso(_)
                    | EventoMotor::ConFormato(_)
                    | EventoMotor::ImagenesSinVer
                    | EventoMotor::Agregado(_)
                    | EventoMotor::NoAgregado(_)
                    | EventoMotor::Leyo { .. },
                )
                | None => {}
            }
        }
    })()
    .unwrap_or_else(|error| Cierre::Error(error.to_string()));
    turno
}
