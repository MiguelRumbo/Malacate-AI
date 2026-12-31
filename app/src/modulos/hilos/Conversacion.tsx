import { ArrowDown, GitFork } from "lucide-react";
import { useLayoutEffect, useMemo, useRef, useState, type ReactNode } from "react";
import type { Envio, Evento, Hilo, Ia, Tarea } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Anillo } from "../../ui/Anillo";
import { AvisoEstado } from "../../ui/AvisoEstado";
import { Boton } from "../../ui/Boton";
import { CajaEscribir } from "../../ui/CajaEscribir";
import { MensajePersona } from "../../ui/MensajePersona";
import { Riel } from "../../ui/Riel";
import { RielMiniatura } from "../../ui/RielMiniatura";
import { Imagenes, useImagenes } from "./Imagenes";
import { Ocupado } from "./Ocupado";
import { EsperaCuota, EsperaLugar, Interrumpido } from "./Interrumpido";
import { Abiertas } from "./trato";
import { iaDe, Turno, type Props as PropsTurno } from "./Turno";
import { useHilo } from "./useHilo";
import "./hilos.css";

const t = textos.hilo;

type Props = Pick<PropsTurno, "nombreModelo" | "LineaPermiso"> & {
  puente: Puente;
  hilo: Hilo;
  /** Para la caja, según la IA del último turno. `eleccion` es `null` si ninguna sirve ahora. */
  caja: (ultima: Ia | null) => { ia: Ia; eleccion: Omit<Envio, "texto"> | null; controles: ReactNode; aquiNo?: string | null };
  /** Las IAs del proyecto que se pueden usar; las que tienen cuota, primero. */
  relevos: { ia: Ia; conCuota: boolean }[];
  permisos: ReactNode;
  hayPermiso: boolean;
  alRevisarIas: () => void;
  /** Para corregir lo que decidió el reparto en el último turno. */
  corregir: (hecho: { turno: number; ia: Ia; tarea: Tarea }) => ReactNode;
  /** Abre otro hilo desde ese turno. */
  alBifurcar: (turno: number) => Promise<void>;
  /** A quién le llega lo que se escribe. Sin `hilo`, al chat del proyecto. */
  donde: { proyecto: string; hilo: string | null };
  /** El turno que la persona buscó: la vista va ahí, aunque haya que cargar lo de antes. */
  salto?: number | null;
  alLlegar?: () => void;
  borrador: string;
  alEscribir: (texto: string) => void;
};

function porTurnos(eventos: Evento[]) {
  const turnos = new Map<number, Evento[]>();
  for (const evento of eventos) {
    const turno = turnos.get(evento.turno);
    if (turno) turno.push(evento);
    else turnos.set(evento.turno, [evento]);
  }
  return [...turnos];
}

/** Este turno terminó lo que otro dejó a medias. */
const siguio = (eventos: Evento[]) => eventos.some((e) => e.contenido.tipo === "Relevo" || e.contenido.tipo === "Espero");

/** El último que empieza antes de la mitad de la vista. Se busca por mitades: pueden ser cientos. */
function turnoEn(vista: HTMLElement) {
  const todos = vista.querySelectorAll<HTMLElement>("[data-turno]");
  const mitad = vista.scrollTop + vista.offsetTop + vista.clientHeight / 2;
  let [desde, hasta] = [0, todos.length - 1];
  while (desde < hasta) {
    const medio = Math.ceil((desde + hasta) / 2);
    if (todos[medio]!.offsetTop <= mitad) desde = medio;
    else hasta = medio - 1;
  }
  return todos.length ? Number(todos[desde]!.dataset.turno) : null;
}

export function Conversacion({ puente, hilo, caja, relevos, permisos, hayPermiso, salto = null, alLlegar, ...props }: Props) {
  const { eventos, cola, cargado, error, reintentar, quedan, falloAnteriores, cargarAnteriores, releerCola } = useHilo(puente, hilo.id);
  const turnos = useMemo(() => porTurnos(eventos), [eventos]);
  const rayas = useMemo(() => turnos.map(([turno, suyos]) => ({ turno, ia: iaDe(suyos) })), [turnos]);
  const abiertas = eventos.flatMap(({ contenido: c }) => (c.tipo === "PropuestaAbierta" ? [c.dato.propuesta] : [])).join(",");
  const imagenes = useImagenes(puente, hilo.proyecto);
  const [fallo, setFallo] = useState<string | null>(null);
  const [lejos, setLejos] = useState(false);
  const [aLaVista, setALaVista] = useState<number | null>(null);
  const vista = useRef<HTMLDivElement>(null);
  const alFinal = useRef(true);
  const antes = useRef<{ primero?: number; alto: number }>({ alto: 0 });
  const estado = hilo.estado.tipo;
  const enMarcha = estado === "Trabajando" || estado === "EsperaPermiso" || estado === "EsperaCuota" || estado === "EsperaLugar";
  const ultima = turnos.reduceRight<Ia | null>((ia, [, delTurno]) => ia ?? iaDe(delTurno), null);
  const { ia, eleccion, controles, aquiNo } = caja(ultima);
  // Lo último que dijo esa IA. Al liberar espacio deja de valer.
  const contexto = turnos
    .filter(([, delTurno]) => iaDe(delTurno) === ia)
    .flatMap(([, delTurno]) => delTurno.flatMap(({ contenido: c }) => (c.tipo === "Contexto" ? [c.dato] : c.tipo === "EspacioLiberado" ? [null] : [])))
    .at(-1);
  const [viendoEspacio, setViendoEspacio] = useState(false);

  const vacio = cargado && !eventos.length && !cola.length && !hayPermiso && estado === "Listo";
  const primero = eventos[0]?.numero;

  // Al final, la vista sigue lo nuevo; si la persona subió, no se mueve lo que está leyendo.
  useLayoutEffect(() => {
    const v = vista.current;
    if (!v) return;
    if (alFinal.current) v.scrollTop = v.scrollHeight;
    else if (primero !== antes.current.primero) v.scrollTop += v.scrollHeight - antes.current.alto;
    antes.current = { primero, alto: v.scrollHeight };
  });

  // La vista también cambia de alto sin que cambie la conversación: la caja crece o la ventana se redimensiona.
  useLayoutEffect(() => {
    const v = vista.current;
    if (!v || typeof ResizeObserver === "undefined") return;
    const observador = new ResizeObserver(() => {
      if (alFinal.current) v.scrollTop = v.scrollHeight;
    });
    observador.observe(v);
    return () => observador.disconnect();
  }, []);

  function alDesplazar() {
    const v = vista.current!;
    alFinal.current = v.scrollHeight - v.scrollTop - v.clientHeight < 40;
    antes.current.alto = v.scrollHeight;
    setLejos(!alFinal.current);
    if (quedan && !falloAnteriores && v.scrollTop < 200) void cargarAnteriores();
    if (turnos.length > 8) setALaVista(turnoEn(v));
  }

  function irA(turno: number) {
    const v = vista.current!;
    const suyo = v.querySelector<HTMLElement>(`[data-turno="${turno}"]`);
    if (!suyo) return;
    alFinal.current = false;
    v.scrollTop = suyo.offsetTop - v.offsetTop;
    setALaVista(turno);
  }

  useLayoutEffect(() => {
    if (salto === null || !cargado) return;
    const esta = turnos.some(([turno]) => turno === salto);
    if (!esta && quedan && !falloAnteriores) return void cargarAnteriores();
    if (esta) irA(salto);
    alLlegar?.();
  }, [salto, cargado, turnos, quedan, falloAnteriores]);

  function irAlFinal() {
    alFinal.current = true;
    vista.current!.scrollTop = vista.current!.scrollHeight;
    setLejos(false);
  }

  /** `yaPaso` es el error que solo significa que la pantalla iba atrasada. */
  async function pedir(accion: () => Promise<void>, yaPaso?: string) {
    setFallo(null);
    try {
      await accion();
    } catch (e) {
      if ((e as { tipo?: string }).tipo !== yaPaso) setFallo(explicar(e));
    }
  }

  const hecho = turnos.at(-1)?.[1].find((e) => e.contenido.tipo === "Inicio")?.contenido;
  const corrige = hecho?.tipo === "Inicio" && hecho.dato.tarea && hilo.copia !== null && hilo.padre === null && !enMarcha ? { ia: hecho.dato.ia, tarea: hecho.dato.tarea } : null;

  const [bifurcando, setBifurcando] = useState(false);
  async function bifurcar(turno: number) {
    setBifurcando(true);
    await pedir(() => props.alBifurcar(turno));
    setBifurcando(false);
  }

  const detener = () => void pedir(() => puente.detener(hilo.id), "SinTurno");

  return (
    <section className={`hilo ${vacio ? "vacio" : ""}`} aria-label={t.conversacion}>
      <p className="solo-lectores" role="status">
        {t.estado[estado]}
      </p>
      <RielMiniatura turnos={rayas} aLaVista={aLaVista ?? rayas.at(-1)?.turno ?? null} alIr={irA} />
      <div className="hilo-vista" ref={vista} onScroll={alDesplazar}>
        <div className="hilo-columna">
          {error ? (
            <div className="hilo-fallo" role="alert">
              <p>
                {textos.fallo.cargar} {error}
              </p>
              <Boton onClick={reintentar}>{textos.fallo.reintentar}</Boton>
            </div>
          ) : (
            !cargado && <p className="hilo-nota">{t.cargando}</p>
          )}
          {vacio && (
            <div className="hilo-nuevo">
              <h2>{t.nuevo.titulo}</h2>
              <p>{t.nuevo.detalle}</p>
            </div>
          )}
          {falloAnteriores && (
            <p className="hilo-alerta" role="alert">
              {textos.fallo.anteriores}
            </p>
          )}
          {quedan && <Boton onClick={() => void cargarAnteriores()}>{t.anteriores}</Boton>}
          <Abiertas.Provider value={abiertas}>
          {turnos.map(([turno, delTurno], i) => (
            <div key={turno} data-turno={turno}>
            <Turno
              eventos={delTurno}
              plegado={i < turnos.length - 1}
              puente={puente}
              deOtraIa={i === 0 && !quedan && hilo.padre !== null}
              seguido={
                i < turnos.length - 1 ? siguio(turnos[i + 1]![1]) : estado === "EsperaCuota"
              }
              nombreModelo={props.nombreModelo}
              LineaPermiso={props.LineaPermiso}
            />
            {corrige && i === turnos.length - 1 && (
              <Riel ia={corrige.ia} trabajando={false}>
                {props.corregir({ turno, ...corrige })}
              </Riel>
            )}
            {hilo.padre === null && hilo.situacion !== "Traido" && (i < turnos.length - 1 ? !siguio(turnos[i + 1]![1]) : !enMarcha) && (
              <button type="button" className="hilo-bifurcar" disabled={bifurcando} title={textos.bifurcar.detalle} onClick={() => void bifurcar(turno)}>
                <GitFork size={13} aria-hidden="true" />
                {textos.bifurcar.accion}
              </button>
            )}
            </div>
          ))}
          </Abiertas.Provider>
          {/* Siempre montado: el aviso de un permiso no se pierde aunque no quede nada que enseñar. */}
          <Riel ia={iaDe(turnos.at(-1)?.[1] ?? [])} trabajando={estado === "Trabajando"}>
            {permisos}
            {hilo.estado.tipo === "Interrumpido" && (
              <Interrumpido
                motivo={hilo.estado.dato}
                ia={ultima ?? ia}
                hayCola={cola.length > 0}
                otras={relevos.filter((r) => r.ia !== (ultima ?? ia))}
                alContinuar={(otra) => void pedir(() => puente.continuar(hilo.id, otra))}
              />
            )}
            {hilo.estado.tipo === "EsperaCuota" && <EsperaCuota {...hilo.estado.dato} hayCola={cola.length > 0} alCancelar={detener} />}
            {estado === "EsperaLugar" && <EsperaLugar ia={ultima ?? ia} alCancelar={detener} />}
            {cola.map((m) => (
              <MensajePersona
                key={m.id}
                texto={m.envio.texto}
                imagenes={m.envio.imagenes && <Imagenes puente={puente} ids={m.envio.imagenes} />}
                pie={
                  <>
                  {m.autor !== "Persona" && <small>{m.autor === "Principal" ? textos.hilosSolos.delPrincipal : textos.hilosSolos.retoma}</small>}
                  {m.autor === "Persona" && estado === "Trabajando" && <small>{textos.seguido.enCola}</small>}
                  <Boton
                    onClick={() =>
                      void pedir(async () => {
                        try {
                          await puente.retirar(m.id);
                        } finally {
                          await releerCola();
                        }
                      }, "YaEnviado")
                    }
                  >
                    {textos.cola.noEnviar}
                  </Boton>
                  </>
                }
              />
            ))}
          </Riel>
        </div>
      </div>

      <div className="hilo-pie">
        {viendoEspacio && <Ocupado key={ia} puente={puente} hilo={hilo.id} ia={ia} enMarcha={enMarcha} alCerrar={() => setViendoEspacio(false)} />}
        {lejos && (
          <Boton className="hilo-al-final" onClick={irAlFinal}>
            <ArrowDown size={14} aria-hidden="true" />
            {t.irAlFinal}
          </Boton>
        )}
        {fallo && (
          <p className="hilo-alerta" role="alert">
            {fallo}
          </p>
        )}
        {eleccion ? (
          <CajaEscribir
            alEnviar={async (texto) => {
              if (imagenes.cargando) throw { tipo: "ImagenInvalida", dato: textos.imagenes.cargando };
              const van = imagenes.puestas;
              await puente.enviar(hilo.id, { texto: texto.trim() ? texto : textos.imagenes.sola(van.length), ...eleccion, ...(van.length && { imagenes: van }) });
              imagenes.quitar(van);
              irAlFinal();
            }}
            trabajando={enMarcha}
            alDetener={detener}
            adjuntos={imagenes.bandeja}
            sinTexto={imagenes.puestas.length > 0}
            alPegarArchivos={(archivos) => void (archivos.length ? imagenes.poner(archivos) : imagenes.ponerCopiada())}
            controles={
              <>
                {imagenes.boton}
                {controles}
                <button type="button" className="ocupado-boton" aria-expanded={viendoEspacio} title={textos.contexto.abrir} onClick={() => setViendoEspacio(!viendoEspacio)}>
                  <Anillo usados={contexto?.usados ?? null} ventana={contexto?.ventana ?? null} />
                </button>
              </>
            }
            estado={estado === "EsperaPermiso" ? t.pausa : estado === "Trabajando" || estado === "EsperaCuota" || estado === "EsperaLugar" ? t.estado[estado] : undefined}
            marcador={estado === "EsperaPermiso" ? textos.caja.marcadorPausa : (enMarcha ? textos.caja.agregarEn : textos.caja.pedirEn)(props.donde.proyecto, props.donde.hilo)}
            explicar={(e) => `${textos.caja.noSeEnvio} ${explicar(e)}`}
            textoInicial={props.borrador}
            alEscribir={props.alEscribir}
          />
        ) : (
          <AvisoEstado
            titulo={t.sinIa(textos.ias[ia])}
            conservado={t.sinIaConservado}
            sigue={aquiNo ? t.aquiNo(textos.ias[ia], aquiNo) : t.sinIaSigue}
            ia={ia}
            acciones={
              <>
                {enMarcha && <Boton onClick={detener}>{textos.caja.detener}</Boton>}
                <Boton onClick={props.alRevisarIas}>{textos.proyectos.revisar}</Boton>
              </>
            }
          />
        )}
      </div>
    </section>
  );
}
