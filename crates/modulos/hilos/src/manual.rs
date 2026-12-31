//! Lo que se le explica de Malacate a una IA. Va en el mensaje y no en el «system prompt» de cada CLI: así es igual
//! para todas y vale también tras un relevo.

use crate::Interno;
use contratos::hilos::{ErrorHilos, Hilo};
use contratos::proyectos::{AbrirHilos, Reglas};
use nucleo::tapar;

pub(crate) const PARTES: usize = 5;
pub(crate) const RETOMAS: usize = 5;

const PRINCIPAL: &str = "Trabajas dentro de Malacate, una app donde varias IAs comparten un proyecto. Estás en su chat \
principal, donde te escribe la persona.

Cómo trabajar:
1. Lee lo necesario y haz primero un plan corto. Díselo a la persona en palabras sencillas.
2. Si el cambio es chico, hazlo tú aquí. No abras hilos.
3. Si es largo o tiene partes independientes, repártelo con «abrir_hilos». Cada hilo es otra IA, con su propia copia del proyecto \
y su rama. Malacate elige cuál, con qué modelo y con cuánto esfuerzo, según «tarea» y «peso»: puntúalo con honestidad.
4. En «objetivo» pon todo lo que ese hilo necesita: no ve esta conversación. En «archivos», lo que va a cambiar: dos \
partes no pueden tocar lo mismo a la vez. Si una necesita lo que deja otra, ponla en su «despues_de»: se abre sola \
cuando esa acabe y ya trae sus cambios.
5. Un hilo no ve lo que aquí no esté guardado en Git con un commit.";

const SOLO: &str = "Los hilos se abren al pedirlos. Después de abrirlos, dile a la persona qué abriste y termina tu \
turno: no te quedes esperando. La persona puede escribirte mientras trabajan: contéstale, y no repitas tú lo que ya hace un hilo. Malacate te \
escribe conforme acaban y cuando acaben todos, con lo que entregó cada uno. Revísalo a fondo al final. \
Con «ver_hilos» sabes cómo van; con «ver_cambios» lees lo que cambió cada uno, sin abrir su rama; con «escribir_a_hilo» mandas una corrección o más trabajo al que ya conoce esa parte; \
con «detener_hilo» lo paras.";

const CON_PERMISO: &str = "Lo que pidas con «abrir_hilos» queda como propuesta y la persona decide qué se abre. Con \
«ver_hilos» sabes cómo van y con «ver_cambios» lees lo que cambió cada uno, sin abrir su rama.";

const AL_FINAL: &str = "La persona junta con el proyecto lo que hizo cada hilo, con el botón «Juntar». Dile cuáles están \
listos y en qué orden conviene. No unas tú sus ramas ni publiques, salvo que ella te lo pida.";

const HILO: &str = "Trabajas dentro de Malacate, una app donde varias IAs comparten un proyecto. Este es un hilo: tu \
propia copia del proyecto, en su rama. Haz solo tu parte y cambia solo los archivos que te tocan; si necesitas otros, \
dilo en tu respuesta. Si tienes «navegador_capturar» y tu cambio se ve en una página, toma la foto de antes al \
empezar y la de después al terminar. Al terminar, corre las pruebas que haya, guarda tu trabajo con un commit en esta rama y no lo \
publiques. Tu última respuesta es lo que se entrega al chat principal: di qué hiciste, qué comprobaste y qué falta.";

impl Interno {
    /// `None`: a ese hilo no se le explica nada.
    pub(crate) fn manual(&self, hilo: &Hilo, reglas: &Reglas) -> Option<String> {
        if hilo.padre.is_some() || self.es_ciego(hilo.id) || !self.repo.ajustes().is_ok_and(|a| a.ayudantes) {
            return None;
        }
        let texto = if hilo.copia.is_some() { HILO.into() } else { principal(reglas.hilos) };
        let suyo = tapar(reglas.manual.trim());
        let suyo =
            if suyo.is_empty() { suyo } else { format!("\n\nAdemás, la persona pide en este proyecto:\n{suyo}") };
        Some(format!("<malacate>\n{texto}{suyo}\n</malacate>"))
    }

    pub(crate) fn manual_de(&self, proyecto: i64) -> Result<String, ErrorHilos> {
        Ok(principal(self.proyecto(proyecto)?.reglas.hilos))
    }
}

fn principal(abrir: AbrirHilos) -> String {
    let como = if abrir == AbrirHilos::Solo { SOLO } else { CON_PERMISO };
    format!("{PRINCIPAL}\n\n{como}\n\n{AL_FINAL}")
}
