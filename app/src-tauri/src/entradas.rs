//! Entrar en la cuenta de una IA desde la app (ADR 0070). Una a la vez: dos se disputarían el puerto por el que vuelve la
//! página.

use crate::taller::Taller;
use contratos::motores::{Cuenta, ErrorMotor, Ia, Motor, PasoEntrada};
use serde::Serialize;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tauri::State;

/// Quien se fue sin terminar no deja un programa esperando.
const PARA_ENTRAR: Duration = Duration::from_secs(10 * 60);
const TURNO: Duration = Duration::from_millis(300);

#[derive(Clone, Serialize)]
pub struct Entrando {
    ia: Ia,
    cuenta: String,
    paso: PasoEntrada,
    #[serde(skip)]
    vez: u64,
}

#[derive(Default, Clone)]
pub struct Entradas(Arc<Mutex<(u64, Option<Entrando>)>>);

impl Entradas {
    fn ahora(&self) -> MutexGuard<'_, (u64, Option<Entrando>)> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// La que hubiera se cancela.
    fn empezar(&self, ia: Ia, cuenta: String) -> u64 {
        let mut ahora = self.ahora();
        ahora.0 += 1;
        let vez = ahora.0;
        ahora.1 = Some(Entrando { ia, cuenta, paso: PasoEntrada::Preparando, vez });
        vez
    }

    /// `false`: esa ya no es la que importa.
    fn va(&self, vez: u64, paso: Option<PasoEntrada>) -> bool {
        match self.ahora().1.as_mut().filter(|e| e.vez == vez) {
            Some(suya) => {
                suya.paso = paso.unwrap_or_else(|| suya.paso.clone());
                true
            }
            None => false,
        }
    }

    fn seguir(&self, vez: u64, motor: &dyn Motor, cuenta: &str, abrir: impl Fn(&str) -> std::io::Result<()>) {
        let fin = self.llevar(vez, motor, cuenta, abrir);
        if let Err(error) = fin {
            self.va(vez, Some(PasoEntrada::Fallo(error.to_string())));
        }
    }

    fn llevar(
        &self,
        vez: u64,
        motor: &dyn Motor,
        cuenta: &str,
        abrir: impl Fn(&str) -> std::io::Result<()>,
    ) -> Result<(), ErrorMotor> {
        let mut entrada = motor.entrar(cuenta)?;
        let hasta = Instant::now() + PARA_ENTRAR;
        while Instant::now() < hasta {
            let paso = entrada.siguiente(TURNO)?;
            let acabo = paso == Some(PasoEntrada::Dentro);
            let url = if let Some(PasoEntrada::Pagina { url, .. }) = &paso { Some(url.clone()) } else { None };
            if !self.va(vez, paso) || acabo {
                return Ok(());
            }
            if let Some(url) = url {
                abrir(&url).map_err(|e| ErrorMotor::Falla(format!("No pude abrir la página: {e}")))?;
            }
        }
        Err(ErrorMotor::Falla("Pasaron 10 minutos sin terminar".into()))
    }
}

fn el_de(taller: &Taller, ia: Ia) -> Result<Arc<dyn Motor>, String> {
    taller.motores.iter().find(|m| m.ia() == ia).cloned().ok_or_else(|| "Esa IA no está".into())
}

#[tauri::command(async)]
pub fn cuentas(taller: State<'_, Taller>, ia: Ia) -> Result<Vec<Cuenta>, String> {
    el_de(&taller, ia)?.cuentas().map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn entrar(taller: State<'_, Taller>, entradas: State<'_, Entradas>, ia: Ia, cuenta: String) -> Result<(), String> {
    let motor = el_de(&taller, ia)?;
    let entradas = entradas.inner().clone();
    let vez = entradas.empezar(ia, cuenta.clone());
    // El programa muere con el hilo que lo abre: este dura lo que la entrada.
    std::thread::spawn(move || entradas.seguir(vez, &*motor, &cuenta, nucleo::abrir_afuera));
    Ok(())
}

#[tauri::command]
pub fn entrando(entradas: State<'_, Entradas>) -> Option<Entrando> {
    entradas.ahora().1.clone()
}

/// La dirección no viene de la pantalla: es la que dio el programa de esa IA.
#[tauri::command(async)]
pub fn abrir_entrada(entradas: State<'_, Entradas>) -> Result<(), String> {
    let paso = entradas.ahora().1.as_ref().map(|e| e.paso.clone());
    let Some(PasoEntrada::Pagina { url, .. }) = paso else { return Err("Ya no hay una página que abrir".into()) };
    nucleo::abrir_afuera(&url).map_err(|e| e.to_string())
}

/// También para olvidar cómo acabó.
#[tauri::command]
pub fn cancelar_entrada(entradas: State<'_, Entradas>) {
    entradas.ahora().1 = None;
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use contratos::motores::*;
    use contratos::permisos::Modo;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Falsa(Vec<Result<PasoEntrada, ErrorMotor>>, Arc<AtomicUsize>);

    impl Entrada for Falsa {
        fn siguiente(&mut self, _: Duration) -> Result<Option<PasoEntrada>, ErrorMotor> {
            if self.0.is_empty() {
                std::thread::sleep(Duration::from_millis(5));
                return Ok(None);
            }
            self.0.remove(0).map(Some)
        }
    }

    impl Drop for Falsa {
        fn drop(&mut self) {
            self.1.fetch_add(1, Ordering::SeqCst);
        }
    }

    struct Doble(Vec<Result<PasoEntrada, ErrorMotor>>, Arc<AtomicUsize>);

    impl Motor for Doble {
        fn ia(&self) -> Ia {
            Ia::Codex
        }
        fn modos(&self) -> Vec<Modo> {
            Vec::new()
        }
        fn version(&self) -> Result<String, ErrorMotor> {
            unreachable!()
        }
        fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
            unreachable!()
        }
        fn cuota(&self) -> Result<Vec<Ventana>, ErrorMotor> {
            unreachable!()
        }
        fn iniciar(&self, _: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
            unreachable!()
        }
        fn entrar(&self, _: &str) -> Result<Box<dyn Entrada>, ErrorMotor> {
            Ok(Box::new(Falsa(self.0.clone(), self.1.clone())))
        }
    }

    fn pagina() -> PasoEntrada {
        PasoEntrada::Pagina { url: "https://github.com/login/device".into(), codigo: None }
    }

    #[test]
    fn rf_120_abre_la_pagina_una_vez_y_suelta_el_programa_al_terminar() {
        let entradas = Entradas::default();
        let (sueltas, abiertas) = (Arc::default(), AtomicUsize::new(0));
        let motor = Doble(vec![Ok(pagina()), Ok(PasoEntrada::Dentro)], Arc::clone(&sueltas));
        let vez = entradas.empezar(Ia::Codex, "chatgpt".into());
        entradas.seguir(vez, &motor, "chatgpt", |_| {
            abiertas.fetch_add(1, Ordering::SeqCst);
            Ok(())
        });
        assert_eq!(entradas.ahora().1.as_ref().unwrap().paso, PasoEntrada::Dentro);
        assert_eq!((abiertas.into_inner(), sueltas.load(Ordering::SeqCst)), (1, 1));
    }

    #[test]
    fn rf_120_si_falla_lo_dice_y_no_abre_paginas_de_otro_sitio() {
        let entradas = Entradas::default();
        let otra = PasoEntrada::Pagina { url: "https://malo.test/".into(), codigo: None };
        let paso = |pasos| {
            let vez = entradas.empezar(Ia::Codex, "chatgpt".into());
            entradas.seguir(vez, &Doble(pasos, Arc::default()), "chatgpt", nucleo::abrir_afuera);
            entradas.ahora().1.as_ref().unwrap().paso.clone()
        };
        assert_eq!(paso(vec![Err(ErrorMotor::Falla("cancelado".into()))]), PasoEntrada::Fallo("cancelado".into()));
        assert!(matches!(paso(vec![Ok(otra)]), PasoEntrada::Fallo(que) if que.contains("no se abre desde aquí")));
    }

    #[test]
    fn rf_120_cancelar_o_empezar_otra_suelta_la_anterior() {
        let entradas = Entradas::default();
        let sueltas: Arc<AtomicUsize> = Arc::default();
        let motor = Doble(vec![Ok(pagina())], sueltas.clone());
        let vez = entradas.empezar(Ia::Codex, "chatgpt".into());
        std::thread::scope(|s| {
            let hilo = s.spawn(|| entradas.seguir(vez, &motor, "chatgpt", |_| Ok(())));
            std::thread::sleep(Duration::from_millis(50));
            entradas.empezar(Ia::Copilot, "copilot".into());
            hilo.join().unwrap();
        });
        assert_eq!(sueltas.load(Ordering::SeqCst), 1);
        assert_eq!(entradas.ahora().1.as_ref().unwrap().ia, Ia::Copilot);
    }
}
