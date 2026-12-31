//! El recorrido de los cambios: la IA del hilo los cuenta paso a paso, con las fotos de antes y después. Ver ADR 0063.

use crate::Interno;
use crate::dirigir::de_seguido;
use crate::turno::guardable;
use contratos::git::Cambios;
use contratos::hilos::*;
use contratos::permisos::Modo;
use contratos::reparto::Tarea;

/// Los archivos que se le nombran a la IA. Los demás los puede ver ella en su carpeta.
const NOMBRADOS: usize = 80;
const PASOS: usize = 12;
const TRAMOS: usize = 12;
const LINEAS: usize = 10;

/// Lo que se ve en la conversación. Lo demás se le agrega al mandarlo.
const PEDIDO: &str = "Cuéntame el recorrido de los cambios.";

/// Todas obligatorias: así lo pide Codex.
pub(crate) const ESQUEMA: &str = r#"{"type":"object","additionalProperties":false,"required":["resumen","pasos","probar","cuidado"],"properties":{"resumen":{"type":"string","description":"Una o dos frases: qué puede hacer la persona ahora que antes no."},"pasos":{"type":"array","maxItems":12,"items":{"type":"object","additionalProperties":false,"required":["titulo","porque","archivos","captura"],"properties":{"titulo":{"type":"string","description":"Qué cambió, sin nombres de código."},"porque":{"type":"string","description":"Por qué hacía falta y qué se nota al usarlo."},"archivos":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["ruta","desde","hasta"],"properties":{"ruta":{"type":"string"},"desde":{"type":["integer","null"]},"hasta":{"type":["integer","null"]}}}},"captura":{"type":["string","null"],"description":"El nombre exacto de una captura de la lista, si muestra este paso."}}}},"probar":{"type":"array","items":{"type":"string"},"description":"Pasos para comprobarlo a mano."},"cuidado":{"type":"array","items":{"type":"string"},"description":"Lo que falta, lo que podría fallar o lo que no se probó."}}}"#;

fn pedido(cambios: &Cambios, capturas: &[Captura]) -> String {
    let archivos: Vec<String> = (cambios.archivos.iter().take(NOMBRADOS))
        .map(|a| format!("- {} (+{} -{})", a.ruta, a.mas.unwrap_or(0), a.menos.unwrap_or(0)))
        .collect();
    let faltan = (cambios.total as usize).saturating_sub(archivos.len());
    let mas = if faltan > 0 { format!("\n- y {faltan} más") } else { String::new() };
    let mut nombres: Vec<&str> = capturas.iter().map(|c| c.nombre.as_str()).collect();
    nombres.dedup();
    let fotos = if nombres.is_empty() {
        "No hay capturas: deja «captura» en null.".into()
    } else {
        format!("Capturas que se tomaron: {}.", nombres.iter().map(|n| format!("«{n}»")).collect::<Vec<_>>().join(", "))
    };
    format!(
        "{PEDIDO} Cuenta lo que cambió desde que empezó. Es para alguien que no lee código: \
         palabras sencillas, en el orden en que se entiende y no en el de los archivos. Junta lo que va junto: de 2 a \
         {PASOS} pasos. Lee los cambios antes de contarlos y no cambies nada. No digas que algo se probó si no se \
         probó.\n\nArchivos que cambiaron:\n{}{mas}\n\n{fotos}\n\nContesta solo con un JSON de esta forma:\n{ESQUEMA}",
        archivos.join("\n")
    )
}

/// `None`: no trae esa forma.
pub(crate) fn leido(dicho: &str) -> Option<Recorrido> {
    let (desde, hasta) = (dicho.find('{')?, dicho.rfind('}')?);
    let mut r: Recorrido = serde_json::from_str(dicho.get(desde..=hasta)?).ok()?;
    let lineas = |l: Vec<String>| l.into_iter().take(LINEAS).map(|t| guardable(&t)).collect();
    r.resumen = guardable(&r.resumen);
    (r.probar, r.cuidado) = (lineas(r.probar), lineas(r.cuidado));
    r.pasos.truncate(PASOS);
    for paso in &mut r.pasos {
        (paso.titulo, paso.porque) = (guardable(&paso.titulo), guardable(&paso.porque));
        paso.archivos.truncate(TRAMOS);
    }
    (!r.resumen.is_empty() || !r.pasos.is_empty()).then_some(r)
}

/// Como lo lee otra IA.
pub(crate) fn redactado(r: &Recorrido) -> String {
    let lista = |titulo: &str, l: &[String]| match l {
        [] => String::new(),
        l => format!("\n{titulo}:\n{}", l.iter().map(|t| format!("- {t}\n")).collect::<String>()),
    };
    let pasos: String =
        r.pasos.iter().enumerate().map(|(n, p)| format!("{}. {}: {}\n", n + 1, p.titulo, p.porque)).collect();
    format!("{}\n\n{pasos}{}{}", r.resumen, lista("Para probarlo", &r.probar), lista("Cuidado", &r.cuidado))
}

impl Interno {
    /// Los cambios de un hilo son desde que nació. El chat del proyecto no nació de ningún lado: lo que falta de guardar.
    fn periodo_de(hilo: &Hilo) -> Periodo {
        if hilo.copia.is_some() { Periodo::TodoElHilo } else { Periodo::SinGuardar }
    }

    pub(crate) fn pedir_recorrido(self: &std::sync::Arc<Self>, hilo: i64) -> Result<EnCola, ErrorHilos> {
        let datos = self.repo.hilo(hilo)?;
        let cambios = self.cambios(hilo, Self::periodo_de(&datos))?;
        if cambios.archivos.is_empty() {
            return Err(ErrorHilos::NadaQueContar);
        }
        // La misma IA: ya sabe qué hizo y por qué.
        let anterior = self.repo.ultimo_envio(hilo)?;
        let ia = datos.ia.or(anterior.as_ref().and_then(|e| e.ia));
        let envio = de_seguido(anterior, PEDIDO.into(), Modo::Plan);
        let (modelo, esfuerzo) = if envio.ia == ia { (envio.modelo, envio.esfuerzo) } else { (None, None) };
        let envio =
            Envio { ia, modelo, esfuerzo, tarea: Some(Tarea::Otra), formato: Some(Formato::Recorrido), ..envio };
        self.enviar(hilo, envio, Autor::Persona)
    }

    /// Con los cambios de ese momento: el mensaje pudo esperar en la cola.
    pub(crate) fn pedido_del_recorrido(&self, hilo: &Hilo) -> Result<String, ErrorHilos> {
        Ok(pedido(&self.cambios(hilo.id, Self::periodo_de(hilo))?, &self.capturas(hilo.id)?))
    }

    pub(crate) fn recorrido(&self, hilo: i64) -> Result<Option<Recorrida>, ErrorHilos> {
        Ok(self.repo.ultimo_recorrido(hilo)?.map(|(recorrido, viejo)| Recorrida { recorrido, viejo }))
    }

    pub(crate) fn capturas(&self, hilo: i64) -> Result<Vec<Captura>, ErrorHilos> {
        let mut ultimas: Vec<Captura> = Vec::new();
        for c in self.repo.capturas(hilo)? {
            ultimas.retain(|u| u.antes != c.antes || u.nombre.to_lowercase() != c.nombre.to_lowercase());
            ultimas.push(c);
        }
        ultimas.sort_by_key(|c| (c.nombre.to_lowercase(), !c.antes));
        Ok(ultimas)
    }

    /// La IA ya tuvo permiso de mirar esa página.
    pub(crate) fn tomar_captura(&self, hilo: i64, turno: i64, nombre: String, antes: bool) -> Result<(), String> {
        let foto = self.servicios.navegador.foto(hilo)?;
        let guardar = || {
            let imagen = self.guardar_imagen(self.repo.hilo(hilo)?.proyecto, &foto)?;
            self.repo.imagen_de_turno(imagen, turno)?;
            self.guardar(hilo, turno, &[Contenido::Captura(Captura { nombre, antes, imagen })], None)
        };
        guardar().map_err(|e| format!("No se pudo guardar la foto: {e:?}"))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rf_117_se_entiende_aunque_venga_entre_texto() {
        let json = r#"{"resumen":"Ya se paga con tarjeta.","pasos":[{"titulo":"Botón","porque":"No había","archivos":[{"ruta":"a.rs","desde":1,"hasta":null}],"captura":"Pago"}],"probar":["Paga"],"cuidado":[]}"#;
        for dicho in [json.to_string(), format!("Claro:\n```json\n{json}\n```\nListo.")] {
            let r = leido(&dicho).unwrap();
            assert_eq!((r.pasos.len(), r.pasos[0].captura.as_deref()), (1, Some("Pago")));
            assert_eq!(redactado(&r), "Ya se paga con tarjeta.\n\n1. Botón: No había\n\nPara probarlo:\n- Paga\n");
        }
        for no in ["No pude.", "{}", "{\"resumen\":\"\",\"pasos\":[],\"probar\":[],\"cuidado\":[]}", "} {"] {
            assert_eq!(leido(no), None, "{no}");
        }
        assert!(serde_json::from_str::<serde_json::Value>(ESQUEMA).is_ok());
    }
}
