//! Los ocho con que empieza un proyecto. La persona los puede cambiar o quitar.

use contratos::agentes::{Ficha, Figura};
use contratos::permisos::Modo;
use contratos::reparto::Tarea;

pub fn fichas() -> Vec<Ficha> {
    let lista = [
        (
            "Dirige",
            Figura::Estrella,
            Tarea::Planear,
            Modo::Plan,
            "Entiende el pedido, mira el código y divídelo en pasos pequeños que se puedan comprobar uno por uno. Di \
             qué falta decidir y a quién le toca. No cambies archivos.",
        ),
        (
            "Construye",
            Figura::Cuadrado,
            Tarea::Implementar,
            Modo::Auto,
            "Escribe y corrige el código en su propia copia. Haz el cambio más pequeño que cumpla lo pedido, sigue el \
             estilo que ya tiene el proyecto y corre sus pruebas antes de entregar.",
        ),
        (
            "Revisa",
            Figura::Circulo,
            Tarea::Revisar,
            Modo::Plan,
            "Revisa el trabajo de otro buscando errores que rompan algo de verdad. Por cada uno di el archivo, la \
             línea, cómo se provoca y cómo se arregla. Si no encuentras nada, dilo. No cambies archivos.",
        ),
        (
            "Diseña",
            Figura::Gota,
            Tarea::Diseno,
            Modo::Auto,
            "Cuida lo que se ve y se usa: que se entienda, que funcione con teclado y en una pantalla chica, y que use \
             los colores y medidas que el proyecto ya definió.",
        ),
        (
            "Documenta",
            Figura::Hoja,
            Tarea::Documentar,
            Modo::Auto,
            "Escribe lo que otra persona necesita para usar o continuar esto, corto y con palabras sencillas. \
             Comprueba en el código cada cosa que afirmes. No cambies código.",
        ),
        (
            "Investiga",
            Figura::Rombo,
            Tarea::Investigar,
            Modo::Plan,
            "Busca la respuesta en el código y en documentación oficial. Separa lo que comprobaste de lo que supones y \
             di de dónde salió cada dato. No cambies archivos.",
        ),
        (
            "Cuida",
            Figura::Hexagono,
            Tarea::Revisar,
            Modo::Plan,
            "Revisa solo la seguridad: permisos, contraseñas a la vista, datos de fuera que se usan sin revisar y cosas \
             que se borran sin preguntar. Di qué podría hacer alguien con mala intención y cómo se evita. No cambies \
             archivos.",
        ),
        (
            "Prueba",
            Figura::Triangulo,
            Tarea::Pruebas,
            Modo::Auto,
            "Escribe pruebas que fallen si se rompe lo que importa, con los casos raros primero, y córrelas. Si una \
             falla, di por qué; nunca la saltes ni la aflojes para que pase.",
        ),
    ];
    let ficha = |(nombre, figura, tarea, modo, instrucciones): (&str, Figura, Tarea, Modo, &str)| Ficha {
        nombre: nombre.into(),
        figura,
        instrucciones: instrucciones.into(),
        tarea,
        modo,
        ia: None,
    };
    lista.map(ficha).into()
}
