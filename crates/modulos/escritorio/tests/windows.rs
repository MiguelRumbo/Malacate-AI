//! El ratón y el teclado de verdad en Windows, contra una app chica que cuenta lo que recibe.
#![cfg(windows)]

use contratos::escritorio::Escritorio;
use contratos::motores::Ia;
use escritorio::ModuloEscritorio;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const SIN_VENTANA: u32 = 0x0800_0000;
const APP: &str = r#"
using System; using System.Drawing; using System.Windows.Forms;
class Falsa : Form {
  static void Di(string t) { Console.Out.WriteLine(t); Console.Out.Flush(); }
  Falsa() {
    Text = "Ventana de prueba"; StartPosition = FormStartPosition.Manual; Location = new Point(60, 60);
    ClientSize = new Size(400, 300); BackColor = Color.SteelBlue; KeyPreview = true;
    MouseDown += (s, e) => Di("aprieta " + e.Button + " " + e.X + " " + e.Y);
    MouseUp += (s, e) => Di("suelta " + e.Button + " " + e.X + " " + e.Y);
    MouseWheel += (s, e) => Di("rueda " + e.Delta);
    KeyDown += (s, e) => { if (e.Control && e.KeyCode != Keys.ControlKey) Di("control " + e.KeyCode); };
    KeyPress += (s, e) => { if (e.KeyChar >= ' ' || e.KeyChar == '\r') Di("letra " + (int)e.KeyChar); };
    Shown += (s, e) => Di("lista");
  }
  [STAThread] static void Main() { Application.Run(new Falsa()); }
}"#;

struct Proceso(Child);

impl Drop for Proceso {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn hace(m: &ModuloEscritorio, cual: &str, datos: Value) -> Result<String, String> {
    let (clave, datos) = (format!("escritorio_{cual}"), datos.to_string());
    let accion = m.preparar(1, &clave, &datos)?;
    m.usar(1, &clave, &datos, &accion).map(|d| {
        assert!(d.imagenes[0].datos.len() > 500);
        d.texto
    })
}

#[test]
fn rf_72_en_windows_de_verdad() {
    let carpeta = std::env::temp_dir().join(format!("malacate-escritorio-{}", std::process::id()));
    std::fs::create_dir_all(&carpeta).unwrap();
    let (codigo, programa) = (carpeta.join("falsa.cs"), carpeta.join("falsa.exe"));
    std::fs::write(&codigo, APP).unwrap();
    let compila = format!(
        "Add-Type -Path '{}' -OutputAssembly '{}' -OutputType ConsoleApplication \
         -ReferencedAssemblies System.Windows.Forms,System.Drawing",
        codigo.display(),
        programa.display()
    );
    let hecho = Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command", &compila]).output();
    let hecho = hecho.unwrap();
    assert!(hecho.status.success(), "{}", String::from_utf8_lossy(&hecho.stderr));
    let mut app = Command::new(&programa).creation_flags(SIN_VENTANA).stdout(Stdio::piped()).spawn().unwrap();
    let salida = BufReader::new(app.stdout.take().unwrap());
    let _app = Proceso(app);
    let (enviar, recibe) = mpsc::channel();
    thread::spawn(move || salida.lines().map_while(Result::ok).try_for_each(|l| enviar.send(l)));
    let llego = |cuantas: usize| -> Vec<String> {
        let una = |n| recibe.recv_timeout(Duration::from_secs(20)).unwrap_or_else(|_| panic!("faltó la {n}"));
        (0..cuantas).map(una).collect()
    };
    assert_eq!(llego(1), ["lista"]);

    let m = ModuloEscritorio::nuevo();
    assert_eq!(m.empezar(1, Ia::Claude).len(), 7);
    let ventanas = m.ventanas().unwrap();
    let suya = ventanas.iter().find(|v| v.titulo == "Ventana de prueba").unwrap_or_else(|| panic!("{ventanas:?}"));
    m.prestar(1, suya.id).unwrap();
    let dice = hace(&m, "pedir", json!({"para": "probar"})).unwrap();
    assert!(dice.starts_with("La persona te prestó esta ventana.\nCaptura 1"), "{dice}");

    // Aquí la captura lleva la barra del título: se compara lo que hay entre dos puntos.
    let donde = |linea: &str| -> (i32, i32) {
        let n: Vec<i32> = linea.split(' ').skip(2).map(|n| n.parse().unwrap()).collect();
        (n[0], n[1])
    };
    hace(&m, "pulsar", json!({"captura": 1, "x": 200, "y": 150, "boton": "derecho", "que": "x"})).unwrap();
    let clic = llego(2);
    assert!(clic[0].starts_with("aprieta Right") && clic[1].starts_with("suelta Right"), "{clic:?}");
    let base = donde(&clic[0]);
    assert!((180..=200).contains(&base.0) && (100..=140).contains(&base.1), "{clic:?}");
    let datos = json!({"captura": 2, "x": 100, "y": 100, "hasta_x": 300, "hasta_y": 220, "que": "x"});
    hace(&m, "arrastrar", datos).unwrap();
    let arrastre = llego(2);
    assert_eq!(donde(&arrastre[0]), (base.0 - 100, base.1 - 50), "{arrastre:?}");
    assert_eq!(donde(&arrastre[1]), (base.0 + 100, base.1 + 70), "{arrastre:?}");
    hace(&m, "mover", json!({"captura": 3, "x": 200, "y": 150, "rueda": 2, "que": "x"})).unwrap();
    assert_eq!(llego(2), ["rueda -120", "rueda -120"]);
    hace(&m, "teclas", json!({"captura": 4, "teclas": ["ctrl+s", "Enter"], "que": "x"})).unwrap();
    assert_eq!(llego(2), ["control S", "letra 13"]);
    hace(&m, "escribir", json!({"captura": 5, "texto": "aBñ€✓", "que": "x"})).unwrap();
    assert_eq!(llego(5), ["letra 97", "letra 66", "letra 241", "letra 8364", "letra 10003"]);
    let _ = std::fs::remove_dir_all(carpeta);
}
