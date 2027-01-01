import { Archive, GitCompare, GitFork, GitMerge, Gauge, History, Info, PencilLine, ScanSearch, SquareTerminal, Trash2, Undo2, Monitor, ChartColumn } from "lucide-react";
import { useCallback, useEffect, useState, type ReactNode } from "react";
import type { Cambios as Lista, Envio, Hilo, Ia, Nota, Periodo, Proyecto, Revisor, Solicitud } from "./contratos";
import type { Puente } from "./puente";
import { explicar, textos } from "./textos/es";
import { Abanico, type EnAbanico } from "./ui/Abanico";
import { Boton } from "./ui/Boton";
import { Cifras } from "./ui/Cifras";
import { BotonLateral, Lateral, useLateral } from "./ui/Lateral";
import type { Accion } from "./ui/Mas";
import { Pantalla, type Marco } from "./ui/Pantalla";
import { Pestanas } from "./ui/Pestanas";
import { enMarcha } from "./ui/estados";
import { esHoy, hora } from "./ui/hora";
import { Deshacer } from "./modulos/git/Deshacer";
import { Cambios } from "./modulos/git/Cambios";
import { Notas } from "./modulos/git/Notas";
import { esPrincipal } from "./modulos/git/Trabajo";
import { Conversacion, type Sabe } from "./modulos/hilos/Conversacion";
import { CambiarNombre } from "./modulos/hilos/CambiarNombre";
import { Entorno } from "./modulos/hilos/Entorno";
import { Librerias } from "./modulos/hilos/Librerias";
import { Terminal } from "./modulos/hilos/Terminal";
import { partes } from "./modulos/hilos/Interrumpido";
import { Navegador } from "./modulos/navegador/Navegador";
import { Consola } from "./modulos/terminal/Consola";

const t = textos.vistaHilo;

export const PARTES_HILO = ["conversacion", "cambios", "vista", "terminal", "detalles"] as const;
export type ParteHilo = (typeof PARTES_HILO)[number];

type DeConversacion = Omit<Parameters<typeof Conversacion>[0], "puente" | "hilo" | "alSaber" | "alSubir" | "alBifurcar" | "viendoEspacio" | "alVerEspacio" | "marcador" | "avisos">;

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  alGuardado: (proyecto: Proyecto) => void;
  hilo: Hilo;
  nombre: string;
  /** Las partes del proyecto, si es su chat. */
  marco: Marco;
  parte: ParteHilo;
  alElegir: (parte: ParteHilo) => void;
  conVista: boolean;
  conTerminal: boolean;
  /** Su copia nació sin los archivos grandes. */
  conLfs: boolean;
  /** Lo que falta contestar, lo primero. */
  pide: Solicitud | undefined;
  conversacion: DeConversacion;
  envio: Omit<Envio, "texto"> | null;
  /** Las que pueden seguir si la actual se detiene; las que tienen cuota, primero. */
  relevos: { ia: Ia; conCuota: boolean }[];
  /** La que llegó a su límite y a qué hora vuelve. */
  agotada: { ia: Ia; hasta: number | null } | null;
  revisores: { ia: Ia; cual: Revisor }[];
  /** Los hilos que avanzan en el proyecto, para su chat. */
  trabajan: EnAbanico[];
  /** Los pasos del pipeline que lo lleva. */
  pasos?: ReactNode;
  alVerConsumo: () => void;
  alEntregar: (() => void) | null;
  alBifurcar: (turno: number) => Promise<void>;
  /** Al archivarlo o borrarlo ya no se ve: vuelve al proyecto. */
  alIrse: () => void;
  /** Un ayudante: volver a quien lo pidió. */
  alVolver: (() => void) | null;
};

/** La frase que domina: qué pasa aquí y si falta la persona. */
function queDice(p: Props, sabe: Sabe | null, cambiados: number): { dato: string; detalle?: string } {
  const { hilo, pide, agotada, trabajan } = p;
  const ia = hilo.ia ? textos.ias[hilo.ia] : null;
  const { estado } = hilo;
  if (pide) return { dato: pide.accion.tipo === "Preguntar" ? t.pregunta : t.faltaPermiso, detalle: t.quiere(ia ?? t.laIa, t.que[pide.accion.tipo]) };
  const vuelve = agotada && agotada.ia !== hilo.ia ? t.vuelve(textos.ias[agotada.ia], agotada.hasta === null ? null : hora(agotada.hasta)) : undefined;
  if (estado.tipo === "Trabajando" || estado.tipo === "EsperaPermiso") return agotada && hilo.antes === agotada.ia && agotada.ia !== hilo.ia ? { dato: t.ahoraSigue(ia!), detalle: vuelve } : { dato: ia ? t.trabaja(ia) : t.empezando, detalle: t.mientras };
  if (estado.tipo === "EsperaCuota") return { dato: (esHoy(estado.dato.hasta) ? textos.espera.hoy : textos.espera.otroDia)(hora(estado.dato.hasta)), detalle: textos.espera.todas };
  if (estado.tipo === "EsperaLugar") return { dato: t.suTurno, detalle: textos.espera.lugarSigue };
  if (estado.tipo === "Interrumpido") return { dato: t.seDetuvo, detalle: `${partes(estado.dato, hilo.ia ?? "Claude").titulo}.` };
  if (hilo.situacion === "Traido") return { dato: t.deFuera, detalle: textos.traer.cabecera };
  if (sabe?.vacio) return { dato: textos.hilo.nuevo.titulo };
  if (esPrincipal(hilo)) return { dato: trabajan.length ? t.avanzan(trabajan.length) : t.queSigue, detalle: vuelve };
  if (hilo.situacion === "Terminado") return { dato: t.terminado, detalle: textos.abrirHilo.entregado };
  if (hilo.situacion === "Archivado") return { dato: t.archivado, detalle: textos.abrirHilo.archivado };
  return cambiados ? { dato: t.paraRevisar, detalle: t.cambio(cambiados) } : { dato: t.listo, detalle: t.sinCambios };
}

/** Un hilo, o el chat del proyecto: su conversación, lo que cambió, cómo se ve y su terminal. Se usa con `key` del hilo. */
export function VistaHilo(p: Props) {
  const { puente, proyecto, hilo, nombre, marco, conVista, conTerminal, alElegir, envio, revisores } = p;
  const principal = esPrincipal(hilo);
  const traido = hilo.situacion === "Traido";
  const parte = traido || (p.parte === "vista" && !conVista) ? "conversacion" : p.parte;
  const estado = hilo.estado.tipo;
  const [sabe, setSabe] = useState<Sabe | null>(null);
  const [corta, setCorta] = useState(() => window.innerHeight < 760);
  const [espacio, setEspacio] = useState(false);
  const [deshacer, setDeshacer] = useState(false);
  const [lateral, setLateral] = useLateral();
  const [nombrando, setNombrando] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  const [periodo, setPeriodo] = useState<Periodo>(principal ? "SinGuardar" : "TodoElHilo");
  const [leido, setLeido] = useState<{ periodo: Periodo; cambios: Lista | null; error: string | null; version: number }>({ periodo, cambios: null, error: null, version: 0 });

  // Se vuelve a leer cada vez que un turno empieza o termina, y al volver a la ventana.
  const leer = useCallback(() => {
    if (traido) return;
    let vivo = true;
    const poner = (cambios: Lista | null, error: string | null) => vivo && setLeido((l) => ({ periodo, cambios, error, version: l.version + 1 }));
    puente.cambios(hilo.id, periodo).then((c) => poner(c, null), (e) => poner(null, explicar(e)));
    return () => void (vivo = false);
  }, [puente, hilo.id, periodo, traido]);
  useEffect(leer, [leer, estado]);
  useEffect(() => {
    const mirar = () => void leer();
    window.addEventListener("focus", mirar);
    return () => window.removeEventListener("focus", mirar);
  }, [leer]);

  const alDia = leido.periodo === periodo ? leido : { cambios: null, error: null, version: leido.version };
  const cuantos = leido.cambios?.total ?? 0;
  const libre = estado === "Listo" || estado === "Interrumpido";
  const hacer = (que: Promise<unknown>, despues?: () => void) => void que.then(despues, (e) => setFallo(explicar(e)));

  // Solo mira, en Plan. El texto es para la IA que releve si esa se queda sin cuota.
  const revisar = ({ ia, cual }: { ia: Ia; cual: Revisor }) =>
    hacer(puente.enviar(hilo.id, { texto: textos.cambios.revisar.pedido[cual], ia, modelo: null, esfuerzo: null, modo: "Plan", tarea: "Revisar", revisor: cual }), () => alElegir("conversacion"));

  const ver = (id: ParteHilo, icono: Accion["icono"]): Accion => ({ id, nombre: t.ver[id], icono, actual: parte === id, alElegir: () => alElegir(id) });
  const mas = (
    <Lateral
      abierto={lateral}
      alCambiar={setLateral}
      grupos={[
        principal ? [ver("cambios", GitCompare), conVista && ver("vista", Monitor), ver("terminal", SquareTerminal)] : [],
        [
          p.alEntregar && cuantos === 0 && { id: "entregar", nombre: textos.entregar.boton, icono: GitMerge, apagada: !libre, alElegir: p.alEntregar },
          !principal && !traido && hilo.padre === null && { id: "nombre", nombre: t.cambiarNombre, icono: PencilLine, alElegir: () => setNombrando(true) },
          sabe?.turno != null && hilo.padre === null && !traido && !enMarcha(hilo) && { id: "camino", nombre: textos.bifurcar.accion, detalle: textos.bifurcar.corto, icono: GitFork, alElegir: () => hacer(p.alBifurcar(sabe.turno!)) },
          !traido && { id: "deshacer", nombre: textos.deshacer.accion, icono: History, apagada: !libre, alElegir: () => (alElegir("conversacion"), setDeshacer(true)) },
          ...(cuantos > 0 ? revisores.map((r) => ({ id: `${r.ia}${r.cual}`, nombre: textos.cambios.revisar.nombre(textos.ias[r.ia], r.cual), detalle: textos.cambios.revisar.detalle, icono: ScanSearch, apagada: !libre, alElegir: () => revisar(r) })) : []),
          !traido && !!sabe && { id: "ocupa", nombre: t.loQueOcupa, detalle: sabe.ocupa === null ? undefined : t.deLaConversacion(sabe.ocupa), icono: Gauge, alElegir: () => (alElegir("conversacion"), setEspacio(true)) },
          { id: "consumo", nombre: textos.consumo.verHilo, icono: ChartColumn, alElegir: p.alVerConsumo },
          !traido && ver("detalles", Info),
        ],
        principal
          ? []
          : traido
            ? [{ id: "quitar", nombre: textos.traer.quitar, detalle: textos.traer.quitarDetalle, icono: Trash2, alElegir: () => hacer(puente.borrarHilo(hilo.id), p.alIrse) }]
            : hilo.padre === null && hilo.situacion !== "Archivado"
              ? [
                  { id: "archivar", nombre: textos.acciones.archivar.nombre, detalle: libre ? undefined : t.primeroDetener, icono: Archive, apagada: !libre, alElegir: () => hacer(puente.archivarHilo(hilo.id), p.alIrse) },
                  { id: "borrar", nombre: textos.acciones.borrar.nombre, detalle: textos.acciones.borrar.efecto, icono: Trash2, apagada: !libre, alElegir: () => hacer(puente.borrarHilo(hilo.id), p.alIrse) },
                ]
              : [],
      ]}
    />
  );

  const nombres: Record<Exclude<ParteHilo, "detalles">, ReactNode> = {
    conversacion: textos.pestanas.hilo,
    cambios: cuantos ? <Cifras texto={t.cambios(cuantos)} /> : textos.panel.partes.cambios,
    vista: t.ver.vistaCorta,
    terminal: textos.panel.partes.terminal,
  };
  const pestanas = (
    <Pestanas
      etiqueta={t.partes}
      opciones={(["conversacion", "cambios", "vista", "terminal"] as const).filter((id) => id !== "vista" || conVista).map((id) => ({ id, nombre: nombres[id] }))}
      valor={parte === "detalles" ? null : parte}
      alElegir={alElegir}
    />
  );
  const enProyecto = principal && parte === "conversacion";
  const { dato, detalle } = queDice(p, sabe, cuantos);
  const otro = {
    cambios: cuantos ? { dato: t.hayCambios(cuantos), detalle: textos.cambios.periodosDetalle[periodo] } : { dato: textos.panel.partes.cambios, detalle: textos.cambios.vacio },
    vista: { dato: textos.navegador.titulo, detalle: textos.navegador.corto },
    terminal: { dato: conTerminal ? textos.consola.titulo : textos.panel.partes.terminal, detalle: conTerminal ? textos.consola.corto : textos.terminal.detalle },
    detalles: { dato: textos.panel.partes.detalles, detalle: undefined },
  };
  const dice = parte === "conversacion" ? { dato, detalle } : otro[parte];
  return (
    <Pantalla
      fija
      corta={corta && parte !== "detalles"}
      sobre={principal ? marco.sobre : nombre}
      pestanas={enProyecto ? marco.pestanas : traido ? undefined : pestanas}
      dato={dice.dato}
      detalle={dice.detalle}
      enVivo={parte}
      lateral={mas}
      acciones={
        <>
          {p.alVolver && (
            <Boton onClick={p.alVolver}>
              <Undo2 size={16} aria-hidden="true" /> {hilo.padre === null ? textos.trabajo.volver : textos.equipo.volver}
            </Boton>
          )}
          {principal && parte === "conversacion" && <Abanico etiqueta={t.trabajan} quienes={p.trabajan} />}
          <BotonLateral abierto={lateral} alCambiar={setLateral} />
          {p.alEntregar && cuantos > 0 && libre && (
            <Boton variante="principal" onClick={p.alEntregar}>
              {textos.entregar.boton}
            </Boton>
          )}
        </>
      }
    >
      {nombrando && <CambiarNombre puente={puente} hilo={hilo} nombre={nombre} alCerrar={() => setNombrando(false)} />}
      {fallo && (
        <p className="vidrio denso hilo-alerta" role="alert">
          {fallo}
        </p>
      )}
      {p.pasos}
      {parte === "conversacion" ? (
        <Conversacion
          {...p.conversacion}
          puente={puente}
          hilo={hilo}
          alBifurcar={(turno) => hacer(p.alBifurcar(turno))}
          alSaber={setSabe}
          alSubir={() => setCorta(true)}
          viendoEspacio={espacio}
          alVerEspacio={setEspacio}
          marcador={enMarcha(hilo) ? (hilo.ia ? t.mientrasTrabaja(textos.ias[hilo.ia]) : textos.caja.marcadorTrabajando) : principal ? textos.caja.pedirEn(marco.sobre as string) : hilo.ia ? t.escribele(textos.ias[hilo.ia]) : textos.caja.marcador}
          avisos={
            <>
              {p.conLfs && <p className="vidrio medio hilo-casi apoyo">{textos.abrirHilo.conLfs}</p>}
              {hilo.copia && !traido && <Librerias key={hilo.id} puente={puente} hilo={hilo} proyecto={proyecto} alGuardado={p.alGuardado} conTerminal={conTerminal} alVerTerminal={() => alElegir("terminal")} />}
              {deshacer && <Deshacer puente={puente} hilo={hilo.id} ocupado={!libre} version={leido.version} alCambiar={() => void leer()} alCerrar={() => setDeshacer(false)} />}
            </>
          }
        />
      ) : parte === "cambios" ? (
        <Cambios puente={puente} hilo={hilo.id} principal={principal} periodo={periodo} alPeriodo={setPeriodo} cambios={alDia.cambios} error={alDia.error} version={alDia.version} envio={envio} ocupado={!libre} />
      ) : parte === "vista" ? (
        <Previa puente={puente} proyecto={proyecto.id} hilo={hilo.id} envio={envio} trabaja={estado === "Trabajando" || estado === "EsperaPermiso"} enCopia={!principal} />
      ) : parte === "terminal" ? (
        <Terminales puente={puente} hilo={hilo.id} conTerminal={conTerminal} />
      ) : (
        <Entorno puente={puente} proyecto={proyecto} hilo={hilo} relevos={p.relevos} />
      )}
    </Pantalla>
  );
}

/** La página, y a su lado las notas que se sacan de ella. */
function Previa({ envio, ...resto }: { puente: Puente; proyecto: number; hilo: number; trabaja: boolean; enCopia: boolean; envio: Omit<Envio, "texto"> | null }) {
  const { puente, hilo } = resto;
  const [notas, setNotas] = useState<Nota[]>([]);
  const leer = useCallback(() => puente.notas(hilo).then(setNotas), [puente, hilo]);
  useEffect(() => void leer().catch(() => {}), [leer]);
  return (
    <Navegador
      {...resto}
      alAnotar={() => void leer().catch(() => {})}
      pedir={envio && (() => puente.enviarNotas(hilo, { ...envio, texto: "" }).then(() => {}))}
      notas={notas.length > 0 && <Notas puente={puente} hilo={hilo} notas={notas} releer={leer} envio={envio} />}
    />
  );
}

const PARTES_TERMINAL = (["tuya", "ias"] as const).map((id) => ({ id, nombre: textos.consola.partes[id] }));

/** La de la persona y lo que corrieron las IAs. */
function Terminales({ puente, hilo, conTerminal }: { puente: Puente; hilo: number; conTerminal: boolean }) {
  const [parte, setParte] = useState<(typeof PARTES_TERMINAL)[number]["id"]>("tuya");
  if (!conTerminal) return <Terminal puente={puente} hilo={hilo} />;
  const partes = <Pestanas juntas etiqueta={textos.consola.partes.etiqueta} opciones={PARTES_TERMINAL} valor={parte} alElegir={setParte} />;
  return parte === "tuya" ? <Consola puente={puente} hilo={hilo} partes={partes} /> : <Terminal puente={puente} hilo={hilo} partes={partes} />;
}
