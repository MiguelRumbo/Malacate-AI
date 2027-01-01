import { ArrowLeft, Database, Download, History } from "lucide-react";
import { useEffect, useState } from "react";
import type { Agente, Filtro, Hilo, Ia, Por, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Mas } from "../../ui/Mas";
import { Menu } from "../../ui/Menu";
import { Pantalla } from "../../ui/Pantalla";
import { Pestanas } from "../../ui/Pestanas";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { conPrecio, dato, fecha, informo, tokens } from "../../ui/formato";
import { Anterior } from "./Anterior";
import { Barras } from "./Barras";
import { Detalle, type Grupo } from "./Detalle";
import { deCache, desde, motivo, PERIODOS, porDia, useLeido, type Periodo } from "./leer";
import { Tiempo } from "./Tiempo";
import { Tipos } from "./Tipos";
import { Usos } from "./Usos";
import "./consumo.css";

const t = textos.consumo;
const VISTAS = (["hilos", "modelos", "dias", "usos"] as const).map((id) => ({ id, nombre: t.vistas[id] }));
type Parte = (typeof VISTAS)[number]["id"];
/** Cómo se junta lo de cada parte. La primera es la que se ve al entrar. */
const GRUPOS = { hilos: ["Hilo", "Proyecto"], modelos: ["Modelo", "Ia", "Esfuerzo", "Tarea"] } as const;
const nombreGrupo = (por: Por) => (por === "Ia" ? t.porTipoCorto : t.por[por as Grupo]);

type Props = {
  puente: Puente;
  proyectos: Proyecto[];
  hilos: Hilo[];
  /** Con qué se abre. */
  proyecto: number | null;
  hilo: number | null;
  nombreDe: (hilo: Hilo) => string;
  nombreModelo: (id: string) => string;
  /** De qué IA es ese modelo. */
  iaDe: (modelo: string) => Ia | null;
  alIr: (proyecto: number) => void;
  alVerHilo: (hilo: Hilo) => void;
  alVolver: () => void;
};

/** Lo que se usó, hilo por hilo. Se mide y se guarda en este equipo. */
export function Consumo({ puente, proyectos, hilos, proyecto, hilo, nombreDe, nombreModelo, iaDe, alIr, alVerHilo, alVolver }: Props) {
  const [alcance, setAlcance] = useState({ proyecto, hilo });
  const [periodo, setPeriodo] = useState<Periodo>("mes");
  const [vista, setVista] = useState<Parte>("hilos");
  const [grupos, setGrupos] = useState<{ hilos: Por; modelos: Por }>({ hilos: "Hilo", modelos: "Modelo" });
  const [hoja, setHoja] = useState<"anterior" | "datos" | null>(null);
  // Sube para volver a leer: al reintentar y al borrar.
  const [version, setVersion] = useState(0);
  const [exportado, setExportado] = useState<{ clave: string; texto: string; fallo: boolean } | null>(null);
  const releer = () => setVersion((v) => v + 1);

  const conGrupo = vista === "hilos" || vista === "modelos" ? vista : null;
  const por: Por = !conGrupo ? "Ia" : conGrupo === "hilos" && alcance.proyecto !== null ? "Hilo" : grupos[conGrupo];
  const filtro: Filtro = { ...alcance, desde: desde(periodo), hasta: null };
  const clave = JSON.stringify([filtro, vista, por, version]);
  const leido = useLeido(clave, async () => {
    const pedidos: Por[] = vista === "dias" ? ["Ia", "Dia", "Hora"] : [por];
    const [informes, usos] = await Promise.all([Promise.all(pedidos.map((p) => puente.consumo(filtro, p))), vista === "usos" ? puente.usos(filtro) : null]);
    return { informes, usos };
  });
  const informes = leido?.dato?.informes;
  const total = informes?.[0]!.total;

  const conAgente = [...new Set(hilos.filter((h) => h.agente !== null).map((h) => h.proyecto))];
  const [agentes, setAgentes] = useState<Agente[]>([]);
  useEffect(() => {
    if (vista !== "usos") return;
    let vivo = true;
    // Sin sus nombres el desglose sirve igual: dice la IA y el hilo.
    Promise.all(conAgente.map((p) => puente.agentes(p).catch(() => []))).then((todos) => vivo && setAgentes(todos.flat()));
    return () => void (vivo = false);
  }, [puente, vista, conAgente.join()]);

  const elegido = proyectos.find((p) => p.id === alcance.proyecto);
  const suyos = hilos.filter((h) => h.proyecto === alcance.proyecto && h.situacion !== "Vaciado");
  const nombreProyecto = (id: number) => proyectos.find((p) => p.id === id)?.nombre ?? t.numerado(t.proyecto, String(id));
  function nombreHilo(id: number) {
    // Ningún hilo de verdad es el cero.
    if (id === 0) return textos.instrucciones.enConsumo;
    const uno = hilos.find((h) => h.id === id);
    if (!uno) return t.numerado(t.hilo, String(id));
    // Cada proyecto tiene su chat: juntos en una tabla, hace falta decir de cuál.
    return uno.copia === null && uno.padre === null && alcance.proyecto === null ? t.chatDe(visible(nombreProyecto(uno.proyecto))) : visible(nombreDe(uno));
  }

  function nombre(clave: string) {
    if (por === "Modelo") return visible(nombreModelo(clave));
    if (por === "Esfuerzo") return (textos.esfuerzos.nombres as Record<string, string>)[clave] ?? visible(clave);
    if (por === "Tarea") return (textos.tareas as Record<string, string>)[clave] ?? visible(clave);
    return por === "Proyecto" ? nombreProyecto(Number(clave)) : nombreHilo(Number(clave));
  }

  function iasDe(clave: string): Ia[] {
    if (por === "Modelo") return [iaDe(clave)].filter((ia) => ia !== null);
    const suyo = por === "Hilo" && hilos.find((h) => h.id === Number(clave));
    return suyo ? [suyo.antes, suyo.ia].filter((ia) => ia !== null) : [];
  }

  function verDe(clave: string) {
    if (por === "Proyecto") return () => setAlcance({ proyecto: Number(clave), hilo: null });
    const suyo = por === "Hilo" && hilos.find((h) => h.id === Number(clave) && h.situacion !== "Vaciado" && h.situacion !== "EnPapelera");
    return suyo ? () => alVerHilo(suyo) : null;
  }

  async function exportar() {
    setExportado(null);
    try {
      if (await puente.exportarConsumo(filtro)) setExportado({ clave, texto: t.exportado, fallo: false });
    } catch (e) {
      setExportado({ clave, texto: `${t.fallo} ${motivo(e)}`, fallo: true });
    }
  }

  function contenido() {
    if (leido?.error)
      return (
        <div role="alert" className="linea">
          {t.fallo} {leido.error} <Boton onClick={releer}>{textos.fallo.reintentar}</Boton>
        </div>
      );
    if (!informes) return <p className="apoyo">{t.cargando}</p>;
    if (total!.turnos === 0) {
      const irA = elegido ?? proyectos[0];
      return (
        <>
          <p className="apoyo">{periodo === "todo" ? t.vacioDetalle : t.vacioPeriodoDetalle}</p>
          <dl className="consumo-glosario">
            {t.glosario.map(([que, es]) => (
              <div key={que}>
                <dt>{que}</dt>
                <dd>{es}</dd>
              </div>
            ))}
          </dl>
          {irA && (
            <div>
              <Boton onClick={() => alIr(irA.id)}>{t.irA(irA.nombre)}</Boton>
            </div>
          )}
        </>
      );
    }
    if (vista === "dias") {
      const puntos = porDia(informes[1]!.filas);
      const pico = puntos.reduce((m, p) => (p.valor > m.valor ? p : m), puntos[0] ?? { clave: "", rotulo: "", valor: 0, texto: "" });
      return (
        <>
          {pico.valor > 0 && (
            <>
              <h3>{t.diaPico(pico.rotulo, pico.texto)}</h3>
              <Barras titulo={t.porDia} columna={t.dia} puntos={puntos} />
              <small>{t.diasVacios}</small>
            </>
          )}
          <Tiempo ia={informes[0]!} hora={informes[2]!} />
        </>
      );
    }
    if (leido!.dato!.usos)
      return (
        <Usos
          informe={leido!.dato!.usos}
          varios={alcance.proyecto === null}
          proyecto={nombreProyecto}
          hilo={nombreHilo}
          agente={(id) => agentes.find((a) => a.id === hilos.find((h) => h.id === id)?.agente)?.ficha.nombre ?? null}
        />
      );
    if (por === "Ia") return <Tipos informe={informes[0]!} />;
    return <Detalle key={por} informe={informes[0]!} por={por as Grupo} nombre={nombre} ias={iasDe} alVer={verDe} />;
  }

  const precios = leido?.dato?.usos?.precios ?? informes?.[0]!.precios ?? null;
  const notas = total && total.turnos > 0
    ? [
        precios && (total.estimado ? t.estimadoCon : t.conPrecios)(fecha(precios, { day: "numeric", month: "long" })),
        conPrecio(total) && `${t.conTusPlanes}.`,
        por === "Modelo" && t.noSuman,
        total.sin_precio > 0 && t.sinPrecioTurnos(total.sin_precio),
        total.anteriores > 0 && t.anterior.enInforme(total.anteriores),
        total.sin_tokens > 0 && t.sinTokens(total.sin_tokens),
        t.noCompara,
      ].filter(Boolean)
    : [];
  const cache = total && informo(total) ? deCache(total) : null;
  const donde = alcance.hilo !== null ? nombreHilo(alcance.hilo) : elegido ? visible(elegido.nombre) : textos.motores.tusIas;
  return (
    <Pantalla
      fija
      className="consumo"
      sobre={`${donde}, ${t.periodos[periodo].toLowerCase()}`}
      dato={!leido ? t.cargando : !total ? textos.fallo.titulo : total.turnos === 0 ? (periodo === "todo" ? t.vacio : t.vacioPeriodo) : informo(total) ? t.deTokens(dato(total, tokens(total))) : t.sinDato}
      detalle={cache !== null ? t.cache(Math.round(cache * 10)) : undefined}
      acciones={
        <>
          <Mas
            grupos={[
              [
                !!elegido && alcance.hilo === null && { id: "anterior", nombre: t.anterior.abrir, icono: History, alElegir: () => setHoja("anterior") },
                { id: "datos", nombre: t.datos, icono: Database, alElegir: () => setHoja("datos") },
              ],
            ]}
          />
          <Boton onClick={alVolver}>
            <ArrowLeft size={16} aria-hidden="true" /> {textos.ajustes.volver}
          </Boton>
          <Boton title={t.exportarDetalle} onClick={() => void exportar()}>
            <Download size={16} aria-hidden="true" /> {t.exportar}
          </Boton>
        </>
      }
      pestanas={<Pestanas etiqueta={t.vistas.etiqueta} opciones={VISTAS} valor={vista} alElegir={setVista} />}
      aparte={
        <div className="consumo-filtros">
          {conGrupo && (conGrupo === "modelos" || alcance.proyecto === null) && (
            <Menu etiqueta={t.agrupar} valor={por} opciones={GRUPOS[conGrupo].map((id) => ({ id, nombre: nombreGrupo(id) }))} alElegir={(id) => setGrupos({ ...grupos, [conGrupo]: id as Por })} />
          )}
          <Menu
            etiqueta={t.proyecto}
            valor={String(alcance.proyecto ?? "")}
            opciones={[{ id: "", nombre: t.todosProyectos }, ...proyectos.map((p) => ({ id: String(p.id), nombre: p.nombre }))]}
            alElegir={(id) => setAlcance({ proyecto: id ? Number(id) : null, hilo: null })}
          />
          {alcance.proyecto !== null && (
            <Menu
              etiqueta={t.hilo}
              valor={String(alcance.hilo ?? "")}
              opciones={[{ id: "", nombre: t.todosHilos }, ...suyos.map((h) => ({ id: String(h.id), nombre: visible(nombreDe(h)) }))]}
              alElegir={(id) => setAlcance({ ...alcance, hilo: id ? Number(id) : null })}
            />
          )}
          <Menu etiqueta={t.periodo} valor={periodo} opciones={PERIODOS} alElegir={(p) => setPeriodo(p as Periodo)} />
        </div>
      }
    >
      {exportado?.clave === clave && (
        <p className="vidrio denso aviso-suelto" role={exportado.fallo ? "alert" : "status"}>
          {exportado.texto}
        </p>
      )}
      {hoja === "anterior" && elegido && <Anterior key={`anterior-${elegido.id}`} puente={puente} proyecto={elegido} alCambiar={releer} alCerrar={() => setHoja(null)} />}
      {/* Con `key`: una confirmación abierta nunca cambia de proyecto por debajo. */}
      {hoja === "datos" && (
        <Datos key={alcance.proyecto ?? "todos"} puente={puente} proyectos={elegido ? [elegido] : proyectos} unico={elegido ?? null} alBorrar={releer} alCerrar={() => setHoja(null)} />
      )}
      <Tarjeta vidrio="denso" className="consumo-hoja" pie={notas.length > 0 && <small>{notas.join(" ")}</small>}>
        <div className="recorre">{contenido()}</div>
      </Tarjeta>
    </Pantalla>
  );
}

type PropsDatos = { puente: Puente; proyectos: Proyecto[]; unico: Proyecto | null; alBorrar: () => void; alCerrar: () => void };

/** Qué se guarda, la pausa de cada proyecto y el borrado. */
function Datos({ puente, proyectos, unico, alBorrar, alCerrar }: PropsDatos) {
  const [pausas, setPausas] = useState<Record<number, boolean>>({});
  const [error, setError] = useState<string | null>(null);
  const [preguntando, setPreguntando] = useState(false);
  const [ocupado, setOcupado] = useState(false);
  const [borrado, setBorrado] = useState(false);
  const [intento, setIntento] = useState(0);
  const ids = proyectos.map((p) => p.id).join();

  useEffect(() => {
    let vivo = true;
    setError(null);
    Promise.all(proyectos.map(async (p) => [p.id, await puente.consumoEnPausa(p.id)] as const)).then(
      (todas) => vivo && setPausas(Object.fromEntries(todas)),
      (e) => vivo && setError(motivo(e)),
    );
    return () => void (vivo = false);
  }, [puente, ids, intento]);

  async function hacer(tarea: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    setBorrado(false);
    try {
      await tarea();
    } catch (e) {
      setError(motivo(e));
    }
    setOcupado(false);
  }

  return (
    <Tarjeta vidrio="denso" titulo={t.datos} nota={t.queSeGuardaDetalle} aparte={<Boton onClick={alCerrar}>{t.cerrar}</Boton>}>
      <div className="lista">
        {proyectos.map((p) => (
          <Renglon key={p.id} nombre={t.medir(p.nombre)} detalle={pausas[p.id] && t.enPausa(p.nombre)}>
            <Interruptor
              etiqueta={t.medir(p.nombre)}
              encendido={pausas[p.id] === false}
              disabled={pausas[p.id] === undefined}
              alCambiar={() =>
                void hacer(async () => {
                  const pausa = !pausas[p.id];
                  await puente.pausarConsumo(p.id, pausa);
                  setPausas((x) => ({ ...x, [p.id]: pausa }));
                })
              }
            />
          </Renglon>
        ))}
      </div>
      {error && (
        <div role="alert" className="linea">
          {t.fallo} {error}
          {proyectos.some((p) => pausas[p.id] === undefined) && <Boton onClick={() => setIntento(intento + 1)}>{textos.fallo.reintentar}</Boton>}
        </div>
      )}
      {preguntando ? (
        <div role="alertdialog" aria-label={t.borrarPregunta} className="pregunta-seguro">
          <strong>{t.borrarPregunta}</strong>
          <p>
            {t.borrarQue(unico?.nombre ?? null)} {t.borrarAviso}
          </p>
          <div>
            <Boton
              variante="grana"
              aria-disabled={ocupado}
              onClick={() =>
                void hacer(async () => {
                  await puente.borrarConsumo(unico?.id ?? null);
                  setPreguntando(false);
                  setBorrado(true);
                  alBorrar();
                })
              }
            >
              {t.borrarSi}
            </Boton>
            <Boton autoFocus onClick={() => setPreguntando(false)}>
              {t.borrarNo}
            </Boton>
          </div>
        </div>
      ) : (
        <div className="linea">
          <Boton onClick={() => setPreguntando(true)}>{t.borrar}</Boton>
          {borrado && <span role="status">{t.borrado}</span>}
        </div>
      )}
    </Tarjeta>
  );
}
