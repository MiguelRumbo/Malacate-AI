import type { Accion } from "../../contratos";
import { textos } from "../../textos/es";

// Un salto de línea dentro de una ruta fingiría ser otra ruta.
const enUnaLinea = (texto: string) => texto.replace(/\n/g, "\\n");

/** Con saltos de línea, solo si así sigue diciendo exactamente lo mismo. */
function legible(json: string): string {
  try {
    const valor: unknown = JSON.parse(json);
    return JSON.stringify(valor) === json ? JSON.stringify(valor, null, 2) : json;
  } catch {
    return json;
  }
}

/** El valor exacto de lo que se quiere hacer. Puede venir de la IA: se muestra solo como comando. */
export function valorDe({ tipo, dato }: Accion): string {
  switch (tipo) {
    case "Leer":
    case "Escribir":
      return dato.rutas.map(enUnaLinea).join("\n");
    case "Ejecutar":
      // La carpeta va primero: nada que escriba el comando puede hacerse pasar por ella.
      return dato.carpeta === null ? dato.comando : `${textos.permiso.enCarpeta}${enUnaLinea(dato.carpeta)}\n\n${dato.comando}`;
    case "Red":
      return dato.destino;
    case "Herramienta":
      return dato.nombre;
    case "Conector":
      return `${dato.conector}: ${dato.herramienta}\n\n${legible(dato.datos)}`;
    case "Navegar":
      return `${enUnaLinea(dato.sitio)}\n\n${dato.que}`;
    case "Manejar":
      return dato.ventana ? `${enUnaLinea(dato.ventana)}\n\n${dato.que}` : dato.que;
    case "Extension":
      return `${enUnaLinea(dato.donde)}\n\n${dato.que}`;
    case "Preguntar":
      return dato.preguntas.map((p) => p.texto).join("\n\n");
    case "Desconocida":
      return dato.que;
  }
}
