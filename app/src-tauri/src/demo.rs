//! IAs simuladas, para usar la ventana sin gastar cuota: MALACATE_SIMULADO=1.

use crate::taller::Motores;
use contratos::motores::*;
use contratos::permisos::{Accion, Modo};
use std::collections::VecDeque;
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;

struct Simulada(Ia);

struct Turno {
    pasos: VecDeque<EventoMotor>,
    espera: Option<String>,
}

pub fn motores() -> Motores {
    [Ia::Claude, Ia::Codex, Ia::Antigravity].map(|ia| Arc::new(Simulada(ia)) as Arc<dyn Motor>).into()
}

fn texto(que: &str) -> EventoMotor {
    EventoMotor::Texto(que.into())
}

fn guion(mensaje: &str) -> Vec<EventoMotor> {
    let mensaje = mensaje.to_lowercase();
    let accion = |id: &str, que: &str, bien, salida: &str| {
        [
            EventoMotor::AccionInicia { id: id.into(), que: que.into() },
            EventoMotor::AccionTermina { id: id.into(), bien, salida: salida.into() },
        ]
    };
    if mensaje.contains("publica") {
        let accion = Accion::Ejecutar { comando: "git push origin main".into(), carpeta: None };
        vec![
            texto("Los cambios están listos. Falta publicarlos.\n\n"),
            EventoMotor::Permiso(SolicitudPermiso { id: "p1".into(), accion }),
        ]
    } else if mensaje.contains("largo") {
        (1..=40)
            .map(|n| texto(&format!("{n}. Una línea más de una respuesta larga, para probar **Detener**.\n")))
            .collect()
    } else if mensaje.contains("cuota") {
        vec![
            texto("Empiezo a revisar.\n"),
            EventoMotor::Limite { reinicio: Some(nucleo::ahora() / 1000 + 3600), detalle: "límite simulado".into() },
        ]
    } else if mensaje.contains("falla") {
        vec![texto("Empiezo a revisar.\n"), EventoMotor::Error("La IA simulada se cerró".into())]
    } else {
        let mut pasos = vec![texto("Reviso el proyecto y te digo qué encontré.\n\n")];
        pasos.extend(accion("a1", "cargo test", true, "12 pruebas pasan"));
        pasos.extend([
            texto("## Resultado\n\nTodo pasa. Hay **dos** cosas por mejorar:\n\n"),
            texto("- El botón de pago no dice el total.\n- Falta probar `carrito/pagar.ts`.\n"),
            EventoMotor::Contexto { usados: 42_000, ventana: Some(200_000) },
        ]);
        pasos
    }
}

impl Motor for Simulada {
    fn ia(&self) -> Ia {
        self.0
    }
    fn modos(&self) -> Vec<Modo> {
        if self.0 == Ia::Antigravity {
            vec![Modo::Plan, Modo::Auto]
        } else {
            vec![Modo::Plan, Modo::Preguntar, Modo::Auto]
        }
    }
    fn version(&self) -> Result<String, ErrorMotor> {
        Ok("simulada".into())
    }
    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        let modelo = |id: &str, nombre: &str, esfuerzos: &[&str]| Modelo {
            id: id.into(),
            nombre: nombre.into(),
            esfuerzos: esfuerzos.iter().map(|e| e.to_string()).collect(),
        };
        Ok(vec![modelo("grande", "Grande", &["low", "medium", "high"]), modelo("ligero", "Ligero", &[])])
    }
    fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
        Err(ErrorMotor::NoDisponible("IA simulada".into()))
    }
    fn iniciar(&self, pedido: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        let mut pasos = VecDeque::from([EventoMotor::Sesion("simulada".into())]);
        pasos.extend(guion(&pedido.mensaje));
        Ok(Box::new(Turno { pasos, espera: None }))
    }
}

impl Sesion for Turno {
    fn siguiente(&mut self, espera: Duration) -> Result<Option<EventoMotor>, ErrorMotor> {
        sleep(espera.min(Duration::from_millis(250)));
        if self.espera.is_some() {
            return Ok(None);
        }
        let paso = self.pasos.pop_front().unwrap_or(EventoMotor::Fin);
        if let EventoMotor::Permiso(solicitud) = &paso {
            self.espera = Some(solicitud.id.clone());
        }
        Ok(Some(paso))
    }
    fn responder(&mut self, permiso: &str, decision: Decision) -> Result<(), ErrorMotor> {
        self.espera.take_if(|e| e == permiso).ok_or(ErrorMotor::PermisoVencido)?;
        self.pasos.push_back(texto(if decision == Decision::Permitir {
            "Listo, quedó publicado (de mentira).\n"
        } else {
            "De acuerdo, no publiqué nada.\n"
        }));
        Ok(())
    }
    fn interrumpir(&mut self) -> Result<(), ErrorMotor> {
        self.espera = None;
        self.pasos.clear();
        Ok(())
    }
}
