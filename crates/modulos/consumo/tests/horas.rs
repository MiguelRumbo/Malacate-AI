//! En su propio archivo: necesita fijar la zona horaria de todo el proceso.

use consumo::ModuloConsumo;
use contratos::consumo::{Consumos, Filtro, Medicion, Por, Suma};
use contratos::motores::{Consumo, Ia};
use contratos::permisos::Modo;
use contratos::reparto::Tarea;
use nucleo::Base;
use std::process::Command;

/// Este de Estados Unidos: el 2027-03-14 adelanta una hora.
const ZONA: &str = "EST5EDT";

#[test]
fn rf_62_las_partes_suman_el_total() {
    // La prueba se vuelve a lanzar con la zona puesta: cambiarla aquí dentro no es seguro.
    if std::env::var("TZ").as_deref() != Ok(ZONA) {
        let estado = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "rf_62_las_partes_suman_el_total"])
            .env("TZ", ZONA)
            .status()
            .unwrap();
        assert!(estado.success());
        return;
    }
    let carpeta = tempfile::TempDir::new().unwrap();
    let modulo = ModuloConsumo::abrir(Base::abrir(&carpeta.path().join("d.db")).unwrap()).unwrap();
    let linea = |modelo: &str, n: u64| Consumo {
        modelo: Some(modelo.into()),
        entrada_nueva: Some(n),
        cache_leida: Some(n * 3),
        cache_escrita: Some(n),
        salida: Some(n),
        razonamiento: Some(1),
    };
    // 13 de marzo a las 23:30, cruzando la medianoche; 14 a la 1:30 y, ya adelantada, a las 3:30.
    let inicios = [1_804_998_600_000, 1_805_005_800_000, 1_805_009_400_000];
    for (i, inicio) in inicios.into_iter().enumerate() {
        let n = i as i64 + 1;
        modulo
            .anotar(&Medicion {
                turno: n,
                hilo: n % 2,
                proyecto: n % 2,
                ia: [Ia::Claude, Ia::Codex, Ia::Claude][i],
                modelo: None,
                esfuerzo: (i == 0).then(|| "high".into()),
                modo: Modo::Auto,
                tarea: (i == 1).then_some(Tarea::Depurar),
                inicio,
                fin: inicio + 3_600_000,
                primer_texto: None,
                espera_permiso: 7,
                espera_cuota: 11,
                // Cifras chicas: cada línea redondea, y el total tiene que seguir cuadrando.
                tokens: vec![linea("claude-sonnet-5-6", 7), linea("claude-haiku-5-5", 3), linea("raro", 1)],
                usos: None,
            })
            .unwrap();
    }
    let claves = |por| {
        modulo.informe(Filtro::default(), por).unwrap().filas.into_iter().map(|f| f.clave.unwrap()).collect::<Vec<_>>()
    };
    assert_eq!(claves(Por::Dia), ["2027-03-13", "2027-03-14"]);
    assert_eq!(claves(Por::Hora), ["01", "03", "23"]);
    let todas = [Por::Ia, Por::Modelo, Por::Esfuerzo, Por::Tarea, Por::Proyecto, Por::Hilo, Por::Dia, Por::Hora];
    for por in todas {
        let informe = modulo.informe(Filtro::default(), por).unwrap();
        let suma = |f: fn(&Suma) -> i64| informe.filas.iter().map(|fila| f(&fila.suma)).sum::<i64>();
        macro_rules! cuadra {
            ($($campo:ident),+) => {$(
                assert_eq!(suma(|s| i64::try_from(s.$campo).unwrap()), i64::try_from(informe.total.$campo).unwrap(), "{por:?} {}", stringify!($campo));
            )+};
        }
        let tokens = |s: &Suma| [s.entrada_nueva, s.cache_leida, s.cache_escrita, s.salida].map(|n| n.unwrap() as i64);
        for i in 0..4 {
            let suyos = informe.filas.iter().map(|f| tokens(&f.suma)[i]).sum::<i64>();
            assert_eq!(suyos, tokens(&informe.total)[i], "{por:?} {i}");
        }
        cuadra!(equivalente, ahorro_cache);
        if por != Por::Modelo {
            cuadra!(turnos, sin_tokens, sin_precio, trabajo, espera_permiso, espera_cuota);
        }
        assert_eq!((informe.total.turnos, informe.total.sin_precio), (3, 3));
    }
}
