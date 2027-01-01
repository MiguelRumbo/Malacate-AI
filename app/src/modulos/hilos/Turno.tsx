import { ChevronRight } from "lucide-react";
import { memo, useContext, type ComponentType, type ReactNode } from "react";
import type { Evento, Ia, Recorrido as Dicho, Respuesta as RespuestaPermiso, Solicitud } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { AccionLinea } from "../../ui/AccionLinea";
import { MensajePersona } from "../../ui/MensajePersona";
import { NombreIa } from "../../ui/NombreIa";
import { Recorrido, useCapturas } from "../../ui/Recorrido";
import { Respuesta } from "../../ui/Respuesta";
import { Riel } from "../../ui/Riel";
import { visible } from "../../ui/BloqueGrana";
import { esHoy, hora } from "../../ui/hora";
import { archivosDe, comandoDe } from "./comandos";
import { Imagenes } from "./Imagenes";
import { LineaAyudante } from "./LineaAyudante";
import { Nudo } from "./Nudo";
import { Propuesta } from "./Propuesta";
import { Trato } from "./trato";

export type Props = {
  eventos: Evento[];
  puente: Puente;
  /** Otra IA siguió, o el hilo está esperando: quedarse sin cuota no es un fallo. */
  seguido: boolean;
  /** Uno que ya quedó atrás: sus acciones van plegadas. */
  plegado: boolean;
  /** Su mensaje lo escribió la IA que pidió este ayudante. */
  deOtraIa: boolean;
  nombreModelo: (ia: Ia, id: string | null) => string | null;
  LineaPermiso: ComponentType<{ solicitud: Solicitud; respuesta: RespuestaPermiso; contestado?: string[][] }>;
};

export const iaDe = (eventos: Evento[]) => {
  for (const { contenido } of eventos) {
    if (contenido.tipo === "Inicio") return contenido.dato.ia;
    if (contenido.tipo === "Relevo") return contenido.dato.a;
  }
  return null;
};

/** «Trabajó 13 min, cambió 4 archivos y corrió 2 comandos». */
function resumen(eventos: Evento[], ques: string[]) {
  const t = textos.turno;
  const desde = eventos.find((e) => e.contenido.tipo === "Inicio")?.cuando ?? eventos[0]!.cuando;
  const archivos = new Set(ques.flatMap(archivosDe)).size;
  const comandos = ques.filter((q) => comandoDe(q) !== null).length;
  const partes = [archivos > 0 && t.archivos(archivos), comandos > 0 && t.comandos(comandos)].filter((p) => p !== false);
  // Deshacer se anota en el turno, pero mucho después.
  const fin = eventos.find((e) => e.contenido.tipo === "Fin" || e.contenido.tipo === "Interrumpido") ?? eventos.at(-1)!;
  return t.y([t.trabajo(Math.floor((fin.cuando - desde) / 60_000)), ...(partes.length ? partes : [t.acciones(ques.length)])]);
}

function QuienVa({ hilos }: { hilos: number[] }) {
  const trato = useContext(Trato);
  return <>{hilos.map((dato) => trato?.nombreTras({ tipo: "Hilo", dato }) ?? textos.encadenados.otro).join(" y ")}.</>;
}

/** En la conversación, con las fotos que el hilo tenga. */
function Contado({ puente, recorrido }: { puente: Puente; recorrido: Dicho }) {
  const hilo = useContext(Trato)?.hilo;
  return <Recorrido leer={puente.imagen} recorrido={recorrido} capturas={useCapturas(puente.capturas, hilo ?? 0, recorrido)} />;
}

function piezas({ eventos, puente, seguido, plegado, deOtraIa, nombreModelo, LineaPermiso }: Props) {
  const inicio = eventos.find((e) => e.contenido.tipo === "Inicio")?.contenido;
  const paquete = inicio?.tipo === "Inicio" ? inicio.dato.paquete : null;
  const hayRelevo = eventos.some((e) => e.contenido.tipo === "Relevo");
  // Dónde va el nudo: ahí cambia de color el riel.
  let nudo: { de: Ia; en: number } | null = null;
  const fines = new Map<string, { bien: boolean; salida: string }>();
  const iniciadas = new Set<string>();
  const respuestas = new Map<number, RespuestaPermiso>();
  const contestado = new Map<number, string[][]>();
  let imagenes: number[] | null = null;
  for (const { contenido: c } of eventos) {
    if (c.tipo === "AccionTermina") fines.set(c.dato.id, c.dato);
    if (c.tipo === "AccionInicia") iniciadas.add(c.dato.id);
    if (c.tipo === "Imagenes") imagenes = c.dato;
    if (c.tipo === "Contestado") contestado.set(c.dato.solicitud, c.dato.respuestas);
    if (c.tipo === "PermisoResuelto") respuestas.set(c.dato.solicitud, c.dato.respuesta);
  }

  const salida: ReactNode[] = [];
  let tramo = null as { numero: number; texto: string } | null;
  const cerrar = () => {
    if (tramo) salida.push(<Respuesta key={tramo.numero} texto={tramo.texto} />);
    tramo = null;
  };
  const hechas: { que: string; linea: ReactNode }[] = [];
  let lugar = -1;
  const accion = (numero: number, id: string, que: string) => {
    const fin = fines.get(id);
    const linea = <AccionLinea key={numero} que={que} bien={fin ? fin.bien : null} salida={fin?.salida ?? ""} />;
    if (!plegado) return void salida.push(linea);
    if (!hechas.length) lugar = salida.push(null) - 1;
    hechas.push({ que, linea });
  };

  for (const { numero, contenido: c } of eventos) {
    // Lo que no se pinta tampoco parte la respuesta en dos.
    if (c.tipo === "Consumo" || c.tipo === "Uso" || c.tipo === "Contexto" || c.tipo === "Fin" || c.tipo === "PermisoResuelto" || c.tipo === "Contestado" || c.tipo === "PropuestaAbierta" || c.tipo === "Imagenes" || c.tipo === "TuvoTurno") continue;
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
      salida.push(<LineaPermiso key={numero} solicitud={c.dato} respuesta={respuesta} contestado={contestado.get(c.dato.id)} />);
      continue;
    }
    cerrar();
    if (c.tipo === "Mensaje") salida.push(<MensajePersona key={numero} texto={c.dato} imagenes={imagenes && <Imagenes puente={puente} ids={imagenes} />} pie={deOtraIa && <small>{textos.equipo.deOtraIa}</small>} />);
    else if (c.tipo === "Agregado") salida.push(<MensajePersona key={numero} texto={c.dato} pie={<small>{textos.seguido.agregado}</small>} />);
    else if (c.tipo === "Captura")
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.recorrido.tomada(visible(c.dato.nombre), c.dato.antes)}
        </p>,
      );
    else if (c.tipo === "Recorrido") salida.push(<Contado key={numero} puente={puente} recorrido={c.dato} />);
    else if (c.tipo === "Encargo") salida.push(<MensajePersona key={numero} texto={c.dato} pie={<small>{textos.hilosSolos.delPrincipal}</small>} />);
    else if (c.tipo === "Retoma")
      salida.push(
        <details key={numero} className="hilo-nota">
          <summary>{textos.hilosSolos.retoma}</summary>
          <p className="hilo-retoma">{visible(c.dato)}</p>
        </details>,
      );
    else if (c.tipo === "DeGitHub")
      salida.push(
        <details key={numero} className="hilo-nota">
          <summary>{textos.vigia.escribio}</summary>
          <p className="hilo-retoma">{visible(c.dato)}</p>
        </details>,
      );
    else if (c.tipo === "SinRetomar")
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.hilosSolos.sinRetomar}
        </p>,
      );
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
    else if (c.tipo === "Dictamen")
      salida.push(
        <section key={numero} className="dictamen" aria-label={textos.dictamen.titulo}>
          <strong>{c.dato.bien ? textos.dictamen.bien : textos.dictamen.corregir}</strong>
          {c.dato.hallazgos.length > 0 && (
            <ul>
              {c.dato.hallazgos.map((h, i) => (
                <li key={i}>{visible(h)}</li>
              ))}
            </ul>
          )}
        </section>,
      );
    else if (c.tipo === "Bifurcado")
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.bifurcar.desde}
        </p>,
      );
    else if (c.tipo === "Traida")
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.traer.nota(textos.ias[c.dato.ia], visible(c.dato.carpeta), c.dato.recortados)}
        </p>,
      );
    else if (c.tipo === "Deshecho" || c.tipo === "Rehecho")
      salida.push(
        <p key={numero} className="hilo-nota">
          {c.tipo === "Deshecho" ? textos.deshacer.hecho(c.dato.archivos) : textos.deshacer.rehecho}
        </p>,
      );
    // Mientras espera se dice a quién. Cuando le toca, queda una sola línea con lo que esperó.
    else if (c.tipo === "EsperaTurno") {
      const despues = eventos.filter((e) => e.numero > numero);
      const comando = <code>{visible(c.dato.comando)}</code>;
      const tuvo = despues.find((e) => e.contenido.tipo === "TuvoTurno")?.contenido;
      const acabo = despues.some((e) => e.contenido.tipo === "Fin" || e.contenido.tipo === "Interrumpido");
      salida.push(
        <p key={numero} className="hilo-nota">
          {tuvo?.tipo === "TuvoTurno" ? textos.pesados.espero(tuvo.dato.segundos, tuvo.dato.sin_lugar) : acabo ? textos.pesados.noLlego : textos.pesados.espera} {comando}
          {!tuvo && !acabo && c.dato.delante.length > 0 && <>. {textos.pesados.delante}<QuienVa hilos={c.dato.delante} /></>}
        </p>,
      );
    }
    else if (c.tipo === "Prepara")
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.preparar.corriendo} <code>{visible(c.dato)}</code>
        </p>,
      );
    else if (c.tipo === "Preparada")
      salida.push(
        c.dato.falla === null ? (
          <p key={numero} className="hilo-nota">
            {textos.preparar.lista}
          </p>
        ) : (
          <details key={numero} className="hilo-nota">
            <summary>{textos.preparar.fallo}</summary>
            <p className="hilo-retoma">{visible(c.dato.falla)}</p>
          </details>
        ),
      );
    else if (c.tipo === "ImagenesSinVer")
      salida.push(
        <p key={numero} className="hilo-nota">
          {textos.imagenes.sinVer}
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
  if (hechas.length === 1) salida[lugar] = hechas[0]!.linea;
  else if (hechas.length)
    salida[lugar] = (
      <details key="hecho" className="turno-plegado">
        <summary>
          {resumen(eventos, hechas.map((h) => h.que))}
          <ChevronRight size={16} aria-hidden="true" />
        </summary>
        <div>{hechas.map((h) => h.linea)}</div>
      </details>
    );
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
    a.plegado === b.plegado &&
    a.nombreModelo === b.nombreModelo &&
    a.LineaPermiso === b.LineaPermiso &&
    a.eventos.length === b.eventos.length &&
    a.eventos.every((e, i) => e === b.eventos[i]),
);
