use super::*;
use contratos::avisos::Aviso;
use contratos::motores::{ErrorMotor, Modelo, Pedido, Sesion};
use contratos::permisos::Modo;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;
use tempfile::TempDir;

type Respuesta = Result<Vec<Ventana>, ErrorMotor>;
type Freno = (Sender<()>, Receiver<()>);

struct Doble {
    ia: Ia,
    respuesta: Mutex<Respuesta>,
    lecturas: AtomicUsize,
    /// Avisa que entró a leer y espera a que la prueba la suelte. Una sola vez.
    freno: Mutex<Option<Freno>>,
}

impl Doble {
    fn nuevo(ia: Ia) -> Arc<Self> {
        Arc::new(Self { ia, respuesta: Mutex::new(Ok(vec![])), lecturas: AtomicUsize::new(0), freno: Mutex::new(None) })
    }
    fn responde(&self, respuesta: Respuesta) {
        *self.respuesta.lock().unwrap() = respuesta;
    }
    fn lecturas(&self) -> usize {
        self.lecturas.load(Ordering::SeqCst)
    }
}

impl Motor for Doble {
    fn ia(&self) -> Ia {
        self.ia
    }
    fn modos(&self) -> Vec<Modo> {
        vec![]
    }
    fn version(&self) -> Result<String, ErrorMotor> {
        unimplemented!()
    }
    fn modelos(&self) -> Result<Vec<Modelo>, ErrorMotor> {
        unimplemented!()
    }
    fn cuota(&self) -> Respuesta {
        self.lecturas.fetch_add(1, Ordering::SeqCst);
        let freno = self.freno.lock().unwrap().take();
        if let Some((entro, soltar)) = freno {
            entro.send(()).unwrap();
            soltar.recv_timeout(Duration::from_secs(5)).unwrap();
        }
        self.respuesta.lock().unwrap().clone()
    }
    fn iniciar(&self, _: Pedido) -> Result<Box<dyn Sesion>, ErrorMotor> {
        unimplemented!()
    }
}

struct Mundo {
    carpeta: TempDir,
    claude: Arc<Doble>,
    codex: Arc<Doble>,
    avisos: Avisos,
    cuotas: ModuloCuotas,
}

fn abrir(carpeta: &TempDir, avisos: &Avisos, motores: Vec<Arc<dyn Motor>>) -> ModuloCuotas {
    let base = Base::abrir(&carpeta.path().join("datos.db")).unwrap();
    ModuloCuotas::abrir(base, avisos.clone(), motores).unwrap()
}

fn mundo() -> Mundo {
    let carpeta = TempDir::new().unwrap();
    let (claude, codex) = (Doble::nuevo(Ia::Claude), Doble::nuevo(Ia::Codex));
    let avisos = Avisos::default();
    let cuotas = abrir(&carpeta, &avisos, vec![claude.clone(), codex.clone()]);
    Mundo { carpeta, claude, codex, avisos, cuotas }
}

impl Mundo {
    fn de(&self, ia: Ia) -> CuotaDeIa {
        self.cuotas.todas().unwrap().into_iter().find(|c| c.ia == ia).unwrap()
    }
    fn pasa_un_minuto(&self) {
        for ultima in self.cuotas.lecturas.lock().unwrap().values_mut() {
            *ultima = Instant::now().checked_sub(Duration::from_secs(61));
        }
    }
}

fn en(segundos: i64) -> i64 {
    nucleo::ahora() / 1000 + segundos
}

fn v(grupo: Option<&str>, minutos: Option<u32>, usado: f64, reinicio: Option<i64>) -> Ventana {
    Ventana { grupo: grupo.map(Into::into), minutos, usado, reinicio }
}

#[test]
fn sin_dato_hay_una_por_motor_y_nada_inventado() {
    let m = mundo();
    let vacia = |ia| CuotaDeIa { ia, ventanas: vec![], leida: None, limite: None, problema: None };
    assert_eq!(m.cuotas.todas().unwrap(), vec![vacia(Ia::Claude), vacia(Ia::Codex)]);
    assert_eq!(m.cuotas.agotada(Ia::Claude).unwrap(), None);
    assert_eq!((m.claude.lecturas(), m.codex.lecturas()), (0, 0));
}

#[test]
fn sin_ventana_de_5_horas_y_en_orden_estable() {
    let m = mundo();
    let semana = v(None, Some(10_080), 100.0, Some(en(900)));
    let opus = v(Some("opus"), Some(300), 10.0, None);
    let sin_duracion = v(None, None, 1.0, None);
    m.claude.responde(Ok(vec![opus.clone(), semana.clone(), sin_duracion.clone()]));
    let antes = nucleo::ahora();
    m.cuotas.actualizar(Ia::Claude).unwrap();
    let c = m.de(Ia::Claude);
    assert_eq!(c.ventanas, vec![sin_duracion, semana.clone(), opus]);
    assert!(c.leida.unwrap() >= antes, "leida va en milisegundos");
    assert_eq!(m.cuotas.agotada(Ia::Claude).unwrap(), semana.reinicio);
}

#[test]
fn reinicios_en_segundos_y_solo_si_son_futuros() {
    let m = mundo();
    let ventanas = [
        v(None, Some(300), 100.0, Some(en(-1))),
        v(None, Some(10_080), 100.0, None),
        v(None, Some(1), 99.9, Some(en(900))),
    ];
    m.cuotas.anotar(Ia::Claude, &ventanas).unwrap();
    assert_eq!(m.cuotas.agotada(Ia::Claude).unwrap(), None);
}

#[test]
fn con_dos_grupos_solo_se_detiene_si_estan_agotados_los_dos() {
    let m = mundo();
    let (pronto, tarde, mas_tarde) = (en(100), en(500), en(900));
    m.cuotas.anotar(Ia::Codex, &[v(Some("gemini"), Some(300), 100.0, Some(pronto))]).unwrap();
    m.cuotas.anotar(Ia::Codex, &[v(Some("otros"), Some(300), 5.0, Some(tarde))]).unwrap();
    assert_eq!(m.cuotas.agotada(Ia::Codex).unwrap(), None);
    m.cuotas
        .anotar(
            Ia::Codex,
            &[v(Some("otros"), Some(300), 100.0, Some(tarde)), v(Some("otros"), Some(10_080), 100.0, Some(mas_tarde))],
        )
        .unwrap();
    assert_eq!(m.cuotas.agotada(Ia::Codex).unwrap(), Some(pronto));
    m.cuotas.anotar(Ia::Codex, &[v(Some("gemini"), Some(300), 100.0, Some(en(1200)))]).unwrap();
    assert_eq!(m.cuotas.agotada(Ia::Codex).unwrap(), Some(mas_tarde));
}

#[test]
fn un_solo_modelo_agotado_no_detiene_a_quien_tiene_ventanas_generales() {
    let m = mundo();
    let ventanas = [v(None, Some(300), 20.0, Some(en(900))), v(Some("opus"), Some(10_080), 100.0, Some(en(900)))];
    m.cuotas.anotar(Ia::Claude, &ventanas).unwrap();
    assert_eq!(m.cuotas.agotada(Ia::Claude).unwrap(), None);
}

#[test]
fn anotar_reemplaza_por_grupo_y_minutos_sin_mirar_mayusculas() {
    let m = mundo();
    let general = v(None, None, 1.0, None);
    m.cuotas.anotar(Ia::Claude, &[general.clone(), v(Some("Opus"), Some(300), 2.0, None)]).unwrap();
    let nuevas = [v(None, None, 3.0, None), v(Some("opus"), Some(300), 4.0, None)];
    m.cuotas.anotar(Ia::Claude, &nuevas).unwrap();
    assert_eq!(m.de(Ia::Claude).ventanas, nuevas.to_vec());
    assert!(m.de(Ia::Claude).leida.is_some());
}

#[test]
fn anotar_nada_no_hace_nada() {
    let m = mundo();
    let oyente = m.avisos.escuchar();
    m.cuotas.anotar(Ia::Claude, &[]).unwrap();
    assert_eq!(m.de(Ia::Claude).leida, None);
    assert!(oyente.try_recv().is_err());
}

#[test]
fn un_usado_imposible_se_descarta_o_se_ajusta() {
    let m = mundo();
    let ventanas = [
        v(None, Some(1), f64::NAN, None),
        v(None, Some(2), f64::INFINITY, None),
        v(None, Some(3), 130.0, None),
        v(None, Some(4), -5.0, None),
    ];
    m.cuotas.anotar(Ia::Claude, &ventanas).unwrap();
    let guardadas = m.de(Ia::Claude).ventanas;
    assert_eq!(guardadas, vec![v(None, Some(3), 100.0, None), v(None, Some(4), 0.0, None)]);
}

#[test]
fn si_la_lectura_falla_el_dato_viejo_se_queda_con_su_hora() {
    let m = mundo();
    let oyente = m.avisos.escuchar();
    let ventana = v(None, Some(300), 40.0, Some(en(900)));
    m.claude.responde(Ok(vec![ventana.clone()]));
    m.cuotas.actualizar(Ia::Claude).unwrap();
    let vieja = m.de(Ia::Claude);
    assert_eq!(oyente.try_recv().unwrap(), Aviso::Cuota(vieja.clone()));

    m.pasa_un_minuto();
    m.claude.responde(Err(ErrorMotor::SinSesion));
    m.cuotas.actualizar(Ia::Claude).unwrap();
    let fallida = m.de(Ia::Claude);
    let problema = Some(ErrorMotor::SinSesion.to_string());
    assert_eq!(fallida, CuotaDeIa { problema, ..vieja.clone() });
    assert_eq!(oyente.try_recv().unwrap(), Aviso::Cuota(fallida));

    m.pasa_un_minuto();
    m.claude.responde(Ok(vec![]));
    m.cuotas.actualizar(Ia::Claude).unwrap();
    let buena = m.de(Ia::Claude);
    assert_eq!((buena.ventanas, buena.problema), (vec![], None));
}

#[test]
fn no_repite_antes_de_un_minuto_ni_tras_un_fallo() {
    let m = mundo();
    m.claude.responde(Err(ErrorMotor::SinSesion));
    m.cuotas.actualizar(Ia::Claude).unwrap();
    m.cuotas.actualizar(Ia::Claude).unwrap();
    assert_eq!(m.claude.lecturas(), 1);
    m.cuotas.actualizar(Ia::Codex).unwrap();
    assert_eq!(m.codex.lecturas(), 1);
    m.pasa_un_minuto();
    m.cuotas.actualizar(Ia::Claude).unwrap();
    assert_eq!(m.claude.lecturas(), 2);
}

#[test]
fn mientras_una_lectura_sigue_no_se_lanza_otra_y_el_limite_la_espera() {
    let m = mundo();
    let fin = en(900);
    m.claude.responde(Ok(vec![v(None, Some(300), 100.0, Some(fin))]));
    let (entro, entrada) = channel();
    let (soltar, espera) = channel();
    *m.claude.freno.lock().unwrap() = Some((entro, espera));
    std::thread::scope(|s| {
        s.spawn(|| m.cuotas.actualizar(Ia::Claude).unwrap());
        entrada.recv_timeout(Duration::from_secs(5)).unwrap();
        // No espera ni lee otra vez; y la base sigue libre.
        m.cuotas.actualizar(Ia::Claude).unwrap();
        assert_eq!(m.de(Ia::Claude).leida, None);
        let limite = s.spawn(|| m.cuotas.anotar_limite(Ia::Claude, None).unwrap());
        std::thread::sleep(Duration::from_millis(100));
        assert!(!limite.is_finished());
        soltar.send(()).unwrap();
        assert_eq!(limite.join().unwrap(), Some(fin));
    });
    assert_eq!(m.claude.lecturas(), 1);
}

#[test]
fn un_limite_con_hora_se_guarda_y_se_quita() {
    let m = mundo();
    let oyente = m.avisos.escuchar();
    let fin = en(900);
    assert_eq!(m.cuotas.anotar_limite(Ia::Claude, Some(fin)).unwrap(), Some(fin));
    assert_eq!(m.de(Ia::Claude).limite, Some(fin));
    assert_eq!(oyente.try_recv().unwrap(), Aviso::Cuota(m.de(Ia::Claude)));
    assert_eq!(m.claude.lecturas(), 0);

    m.cuotas.quitar_limite(Ia::Claude).unwrap();
    assert_eq!(m.de(Ia::Claude).limite, None);
    assert_eq!(oyente.try_recv().unwrap(), Aviso::Cuota(m.de(Ia::Claude)));
    m.cuotas.quitar_limite(Ia::Claude).unwrap();
    assert!(oyente.try_recv().is_err());
}

#[test]
fn manda_el_reinicio_mayor_entre_el_limite_y_las_ventanas() {
    let m = mundo();
    let (menor, mayor) = (en(100), en(900));
    m.cuotas.anotar(Ia::Claude, &[v(None, Some(300), 100.0, Some(mayor))]).unwrap();
    assert_eq!(m.cuotas.anotar_limite(Ia::Claude, Some(menor)).unwrap(), Some(mayor));
}

#[test]
fn un_limite_sin_hora_se_pregunta_aunque_se_haya_leido_hace_nada() {
    let m = mundo();
    m.cuotas.actualizar(Ia::Claude).unwrap();
    let fin = en(900);
    m.claude.responde(Ok(vec![v(None, Some(300), 100.0, Some(fin))]));
    assert_eq!(m.cuotas.anotar_limite(Ia::Claude, None).unwrap(), Some(fin));
    assert_eq!(m.claude.lecturas(), 2);
}

#[test]
fn un_limite_pasado_no_se_guarda_y_si_no_se_sabe_es_ninguno() {
    let m = mundo();
    assert_eq!(m.cuotas.anotar_limite(Ia::Claude, Some(en(0))).unwrap(), None);
    m.claude.responde(Err(ErrorMotor::SinSesion));
    assert_eq!(m.cuotas.anotar_limite(Ia::Claude, Some(en(-60))).unwrap(), None);
    assert_eq!(m.claude.lecturas(), 2);
    assert_eq!(m.de(Ia::Claude).limite, None);
}

#[test]
fn un_limite_que_ya_paso_deja_de_verse() {
    let m = mundo();
    let fin = en(2);
    m.cuotas.anotar_limite(Ia::Claude, Some(fin)).unwrap();
    std::thread::sleep(Duration::from_millis(2100));
    assert_eq!(m.de(Ia::Claude).limite, None);
    assert_eq!(m.cuotas.agotada(Ia::Claude).unwrap(), None);
}

#[test]
fn al_volver_a_abrir_la_base_esta_todo() {
    let m = mundo();
    let ventanas = [v(None, None, 12.5, None), v(Some("opus"), Some(300), 100.0, Some(en(900)))];
    m.cuotas.anotar(Ia::Claude, &ventanas).unwrap();
    m.cuotas.anotar_limite(Ia::Claude, Some(en(900))).unwrap();
    m.codex.responde(Err(ErrorMotor::SinSesion));
    m.cuotas.actualizar(Ia::Codex).unwrap();
    let antes = m.cuotas.todas().unwrap();
    let otra = abrir(&m.carpeta, &m.avisos, vec![m.claude.clone(), m.codex.clone()]);
    assert_eq!(otra.todas().unwrap(), antes);
}
