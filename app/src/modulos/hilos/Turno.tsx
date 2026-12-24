import { memo, type ComponentType, type ReactNode } from "react";
import type { Evento, Ia, Respuesta as RespuestaPermiso, Solicitud } from "../../contratos";
import { textos } from "../../textos/es";
import { AccionLinea } from "../../ui/AccionLinea";
import { MensajePersona } from "../../ui/MensajePersona";
import { NombreIa } from "../../ui/NombreIa";
import { Respuesta } from "../../ui/Respuesta";
import { Riel } from "../../ui/Riel";

export type Props = {
  eventos: Evento[];
  nombreModelo: (ia: Ia, id: string | null) => string | null;
  LineaPermiso: ComponentType<{ solicitud: Solicitud; respuesta: RespuestaPermiso }>;
};

export const iaDe = (eventos: Evento[]) => {
  for (const { contenido } of eventos) if (contenido.tipo === "Inicio") return contenido.dato.ia;
  return null;
};

function piezas({ eventos, nombreModelo, LineaPermiso }: Props): ReactNode[] {
  const fines = new Map<string, { bien: boolean; salida: string }>();
  const iniciadas = new Set<string>();
  const respuestas = new Map<number, RespuestaPermiso>();
  for (const { contenido: c } of eventos) {
    if (c.tipo === "AccionTermina") fines.set(c.dato.id, c.dato);
    if (c.tipo === "AccionInicia") iniciadas.add(c.dato.id);
    if (c.tipo === "PermisoResuelto") respuestas.set(c.dato.solicitud, c.dato.respuesta);
  }

  const salida: ReactNode[] = [];
  let tramo = null as { numero: number; texto: string } | null;
  const cerrar = () => {
    if (tramo) salida.push(<Respuesta key={tramo.numero} texto={tramo.texto} />);
    tramo = null;
  };
  const accion = (numero: number, id: string, que: string) => {
    const fin = fines.get(id);
    salida.push(<AccionLinea key={numero} que={que} bien={fin ? fin.bien : null} salida={fin?.salida ?? ""} />);
  };

  for (const { numero, contenido: c } of eventos) {
    // Lo que no se pinta tampoco parte la respuesta en dos.
    if (c.tipo === "Consumo" || c.tipo === "Contexto" || c.tipo === "Fin" || c.tipo === "PermisoResuelto") continue;
    if (c.tipo === "Texto") {
      tramo = { numero: tramo?.numero ?? numero, texto: (tramo?.texto ?? "") + c.dato };
      continue;
    }
    if (c.tipo === "AccionTermina") {
      // Si su inicio quedó en una página anterior, se muestra igual.
      if (!iniciadas.has(c.dato.id)) {
        cerrar();
        accion(numero, c.dato.id, textos.hilo.accion);
      }
      continue;
    }
    if (c.tipo === "Permiso") {
      const respuesta = respuestas.get(c.dato.id);
      // Mientras espera, el bloque va al final de la conversación.
      if (!respuesta) continue;
      cerrar();
      salida.push(<LineaPermiso key={numero} solicitud={c.dato} respuesta={respuesta} />);
      continue;
    }
    cerrar();
    if (c.tipo === "Mensaje") salida.push(<MensajePersona key={numero} texto={c.dato} />);
    else if (c.tipo === "Inicio") salida.push(<NombreIa key={numero} ia={c.dato.ia} detalle={nombreModelo(c.dato.ia, c.dato.modelo)} />);
    else if (c.tipo === "AccionInicia") accion(numero, c.dato.id, c.dato.que);
    else
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.hilo.estado.Interrumpido}
        </p>,
      );
  }
  cerrar();
  return salida;
}

/** Solo se vuelve a dibujar el turno que cambió. */
export const Turno = memo(
  (props: Props) => <Riel ia={iaDe(props.eventos)}>{piezas(props)}</Riel>,
  (a, b) =>
    a.nombreModelo === b.nombreModelo &&
    a.LineaPermiso === b.LineaPermiso &&
    a.eventos.length === b.eventos.length &&
    a.eventos.every((e, i) => e === b.eventos[i]),
);
