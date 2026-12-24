import { memo, type ComponentType, type ReactNode } from "react";
import type { Evento, Ia, Respuesta as RespuestaPermiso, Solicitud } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { AccionLinea } from "../../ui/AccionLinea";
import { MensajePersona } from "../../ui/MensajePersona";
import { NombreIa } from "../../ui/NombreIa";
import { Respuesta } from "../../ui/Respuesta";
import { Riel } from "../../ui/Riel";
import { visible } from "../../ui/BloqueGrana";
import { esHoy, hora } from "../../ui/hora";
import { LineaAyudante } from "./LineaAyudante";
import { Nudo } from "./Nudo";
import { Propuesta } from "./Propuesta";

export type Props = {
  eventos: Evento[];
  puente: Puente;
  /** Otra IA siguió, o el hilo está esperando: quedarse sin cuota no es un fallo. */
  seguido: boolean;
  /** Su mensaje lo escribió la IA que pidió este ayudante. */
  deOtraIa: boolean;
  nombreModelo: (ia: Ia, id: string | null) => string | null;
  LineaPermiso: ComponentType<{ solicitud: Solicitud; respuesta: RespuestaPermiso }>;
};

export const iaDe = (eventos: Evento[]) => {
  for (const { contenido } of eventos) {
    if (contenido.tipo === "Inicio") return contenido.dato.ia;
    if (contenido.tipo === "Relevo") return contenido.dato.a;
  }
  return null;
};

function piezas({ eventos, puente, seguido, deOtraIa, nombreModelo, LineaPermiso }: Props) {
  const inicio = eventos.find((e) => e.contenido.tipo === "Inicio")?.contenido;
  const paquete = inicio?.tipo === "Inicio" ? inicio.dato.paquete : null;
  const hayRelevo = eventos.some((e) => e.contenido.tipo === "Relevo");
  // Dónde va el nudo: ahí cambia de color el riel.
  let nudo: { de: Ia; en: number } | null = null;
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
    if (c.tipo === "Consumo" || c.tipo === "Contexto" || c.tipo === "Fin" || c.tipo === "PermisoResuelto" || c.tipo === "PropuestaAbierta") continue;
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
    if (c.tipo === "Mensaje") salida.push(<MensajePersona key={numero} texto={c.dato} pie={deOtraIa && <small>{textos.equipo.deOtraIa}</small>} />);
    else if (c.tipo === "Inicio") {
      if (paquete !== null && !hayRelevo) salida.push(<Nudo key={`p${numero}`} puente={puente} titulo={textos.nudo.soloPaquete} paquete={paquete} />);
      salida.push(<NombreIa key={numero} ia={c.dato.ia} detalle={nombreModelo(c.dato.ia, c.dato.modelo)} />);
      if (c.dato.regla)
        salida.push(
          <small key={`r${numero}`} className="hilo-motivo">
            {textos.equipo.regla(visible(c.dato.regla))}
          </small>,
        );
    } else if (c.tipo === "Relevo") {
      const { de, a, por_que } = c.dato;
      const cuando = eventos.find((e) => e.numero === numero)!.cuando / 1000;
      nudo = { de, en: salida.length };
      salida.push(
        <Nudo
          key={numero}
          relevo
          puente={puente}
          titulo={textos.nudo[por_que](textos.ias[de], textos.ias[a])}
          cuando={(esHoy(cuando) ? textos.nudo.hoy : textos.nudo.otroDia)(hora(cuando))}
          paquete={paquete}
        />,
      );
    } else if (c.tipo === "Espero") {
      const min = Math.floor((eventos.find((e) => e.numero === numero)!.cuando - c.dato.desde) / 60_000);
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.nudo.espero(textos.nudo.duracion(min))}
        </p>,
      );
    } else if (c.tipo === "Creados")
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.entorno.nuevos(c.dato.slice(0, 5).map(visible), c.dato.length)}
        </p>,
      );
    else if (c.tipo === "EspacioLiberado")
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.contexto.liberado(textos.ias[c.dato.ia])}
        </p>,
      );
    else if (c.tipo === "Entrega")
      salida.push(
        <section key={numero} className="hilo-entrega" aria-label={textos.hilo.entrega(visible(c.dato.titulo))}>
          <strong>{textos.hilo.entrega(visible(c.dato.titulo))}</strong>
          {c.dato.resumen && <Respuesta texto={c.dato.resumen} />}
          <small>
            {textos.ias[c.dato.ia]}
            {c.dato.rama && (
              <>
                {" · "}
                <code>{visible(c.dato.rama)}</code>
              </>
            )}
          </small>
          {!!c.dato.total && (
            <details>
              <summary>{textos.hilo.entregaArchivos(c.dato.total)}</summary>
              <ul>
                {c.dato.archivos.map((archivo) => (
                  <li key={archivo}>
                    <code>{visible(archivo)}</code>
                  </li>
                ))}
              </ul>
            </details>
          )}
        </section>,
      );
    else if (c.tipo === "Propuesta") salida.push(<Propuesta key={numero} numero={numero} partes={c.dato} />);
    else if (c.tipo === "Ayudante") salida.push(<LineaAyudante key={numero} {...c.dato} />);
    else if (c.tipo === "AccionInicia") accion(numero, c.dato.id, c.dato.que);
    else if (!(seguido && c.dato.tipo === "SinCuota"))
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.hilo.estado.Interrumpido}
        </p>,
      );
  }
  cerrar();
  return { salida, nudo: nudo as { de: Ia; en: number } | null };
}

function dibujar(props: Props) {
  const { salida, nudo } = piezas(props);
  const ia = iaDe(props.eventos);
  if (!nudo) return <Riel ia={ia}>{salida}</Riel>;
  return (
    <>
      {nudo.en > 0 && <Riel ia={nudo.de}>{salida.slice(0, nudo.en)}</Riel>}
      <Riel ia={ia}>{salida.slice(nudo.en)}</Riel>
    </>
  );
}

/** Solo se vuelve a dibujar el turno que cambió. */
export const Turno = memo(
  dibujar,
  (a, b) =>
    a.puente === b.puente &&
    a.seguido === b.seguido &&
    a.nombreModelo === b.nombreModelo &&
    a.LineaPermiso === b.LineaPermiso &&
    a.eventos.length === b.eventos.length &&
    a.eventos.every((e, i) => e === b.eventos[i]),
);
