import { Lock } from "lucide-react";
import { useEffect, useState } from "react";
import type { Agente, Filtro, Hilo, Informe, InformeDeUsos, Por, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Menu } from "../../ui/Menu";
import { Pestanas } from "../../ui/Pestanas";
import { Anterior } from "./Anterior";
import { Detalle, type Grupo } from "./Detalle";
import { Resumen } from "./Resumen";
import { Tiempo } from "./Tiempo";
import { Usos } from "./Usos";
import "./consumo.css";

const t = textos.consumo;
const VISTAS = (["resumen", "tiempo", "detalle", "usos"] as const).map((id) => ({ id, nombre: t.vistas[id] }));
/** Cuántos días antes de hoy empieza cada periodo. */
const DIAS = { hoy: 0, semana: 6, mes: 29, todo: null };
const PERIODOS = (["hoy", "semana", "mes", "todo"] as const).map((id) => ({ id, nombre: t.periodos[id] }));
const GRUPOS: Grupo[] = ["Modelo", "Esfuerzo", "Tarea", "Hilo"];

/** A medianoche de este equipo; `Date` se encarga de los cambios de horario. */
function desde(dias: number | null) {
  if (dias === null) return null;
  const hoy = new Date();
  return new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() - dias).getTime();
}

/** El contrato entrega sus errores como texto. */
const motivo = (e: unknown) => (typeof e === "string" ? visible(e) : explicar(e));

type Props = {
  puente: Puente;
  proyectos: Proyecto[];
  hilos: Hilo[];
  /** Con qué se abre. */
  proyecto: number | null;
  hilo: number | null;
  nombreDe: (hilo: Hilo) => string;
  nombreModelo: (id: string) => string;
  alIr: (proyecto: number) => void;
};

export function Consumo({ puente, proyectos, hilos, proyecto, hilo, nombreDe, nombreModelo, alIr }: Props) {
  const [alcance, setAlcance] = useState({ proyecto, hilo });
  const [periodo, setPeriodo] = useState<keyof typeof DIAS>("mes");
  const [vista, setVista] = useState<(typeof VISTAS)[number]["id"]>("resumen");
  const [grupo, setGrupo] = useState<Grupo>("Modelo");
  // Sube para volver a leer: al reintentar y al borrar.
  const [version, setVersion] = useState(0);
  const [exportado, setExportado] = useState<{ clave: string; texto: string; fallo: boolean } | null>(null);
  const releer = () => setVersion((v) => v + 1);

  const por = grupo === "Proyecto" && alcance.proyecto !== null ? "Modelo" : grupo;
  const filtro: Filtro = { ...alcance, desde: desde(DIAS[periodo]), hasta: null };
  const pedidos: Por[] = vista === "resumen" ? ["Ia", "Dia"] : vista === "tiempo" ? ["Ia", "Hora"] : [por];
  const clave = JSON.stringify([filtro, pedidos, vista === "usos", version]);
  const [leido, setLeido] = useState<{ clave: string; informes?: Informe[]; usos?: InformeDeUsos | null; error?: string } | null>(null);

  useEffect(() => {
    let vivo = true;
    Promise.all([Promise.all(pedidos.map((p) => puente.consumo(filtro, p))), vista === "usos" ? puente.usos(filtro) : null]).then(
      ([informes, usos]) => vivo && setLeido({ clave, informes, usos }),
      (e) => vivo && setLeido({ clave, error: motivo(e) }),
    );
    return () => void (vivo = false);
  }, [puente, clave]);

  const conAgente = [...new Set(hilos.filter((h) => h.agente !== null).map((h) => h.proyecto))];
  const [agentes, setAgentes] = useState<Agente[]>([]);
  useEffect(() => {
    if (vista !== "usos") return;
    let vivo = true;
    // Sin sus nombres el desglose sirve igual: dice la IA y el hilo.
    Promise.all(conAgente.map((p) => puente.agentes(p).catch(() => []))).then((todos) => vivo && setAgentes(todos.flat()));
    return () => void (vivo = false);
  }, [puente, vista, conAgente.join()]);

  // Lo leído con otro filtro no se enseña.
  const actual = leido?.clave === clave ? leido : null;
  const informes = actual?.informes;

  const elegido = proyectos.find((p) => p.id === alcance.proyecto);
  const suyos = hilos.filter((h) => h.proyecto === alcance.proyecto && h.situacion !== "Vaciado");

  const nombreProyecto = (id: number) => proyectos.find((p) => p.id === id)?.nombre ?? t.numerado(t.proyecto, String(id));
  function nombreHilo(id: number) {
    // Ningún hilo de verdad es el cero.
    if (id === 0) return textos.instrucciones.enConsumo;
    const uno = hilos.find((h) => h.id === id);
    return uno ? visible(nombreDe(uno)) : t.numerado(t.hilo, String(id));
  }

  function nombre(clave: string) {
    if (por === "Modelo") return visible(nombreModelo(clave));
    if (por === "Esfuerzo") return (textos.esfuerzos.nombres as Record<string, string>)[clave] ?? visible(clave);
    if (por === "Tarea") return (textos.tareas as Record<string, string>)[clave] ?? visible(clave);
    return por === "Proyecto" ? nombreProyecto(Number(clave)) : nombreHilo(Number(clave));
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
    if (actual?.error)
      return (
        <div role="alert" className="consumo-fila">
          {t.fallo} {actual.error} <Boton onClick={releer}>{textos.fallo.reintentar}</Boton>
        </div>
      );
    if (!informes) return <p>{t.cargando}</p>;
    if (informes[0]!.total.turnos === 0) {
      const irA = elegido ?? proyectos[0];
      return (
        <>
          <section className="consumo-vacio">
            <h2>{periodo === "todo" ? t.vacio : t.vacioPeriodo}</h2>
            <p>{periodo === "todo" ? t.vacioDetalle : t.vacioPeriodoDetalle}</p>
            {irA && (
              <Boton variante="principal" onClick={() => alIr(irA.id)}>
                {t.irA(irA.nombre)}
              </Boton>
            )}
          </section>
          <section>
            <h2>{t.significa}</h2>
            <dl>
              {t.glosario.map(([que, es]) => (
                <div key={que}>
                  <dt>{que}</dt>
                  <dd>{es}</dd>
                </div>
              ))}
            </dl>
          </section>
        </>
      );
    }
    if (vista === "resumen") return <Resumen ia={informes[0]!} dia={informes[1]!} />;
    if (vista === "tiempo") return <Tiempo ia={informes[0]!} hora={informes[1]!} />;
    if (actual.usos)
      return (
        <Usos
          informe={actual.usos}
          varios={alcance.proyecto === null}
          proyecto={nombreProyecto}
          hilo={nombreHilo}
          agente={(id) => agentes.find((a) => a.id === hilos.find((h) => h.id === id)?.agente)?.ficha.nombre ?? null}
        />
      );
    return (
      <Detalle
        informe={informes[0]!}
        por={por}
        grupos={alcance.proyecto === null ? [...GRUPOS, "Proyecto"] : GRUPOS}
        alAgrupar={setGrupo}
        nombre={nombre}
        alExportar={() => void exportar()}
      />
    );
  }

  return (
    <div className="consumo">
      <header>
        <h1>{t.titulo}</h1>
        <Pestanas juntas etiqueta={t.vistas.etiqueta} opciones={VISTAS} valor={vista} alElegir={setVista} />
        <div className="consumo-filtros">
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
          <Pestanas juntas etiqueta={t.periodo} opciones={PERIODOS} valor={periodo} alElegir={setPeriodo} />
        </div>
      </header>
      {exportado?.clave === clave && <p role={exportado.fallo ? "alert" : "status"}>{exportado.texto}</p>}
      {contenido()}
      {elegido && alcance.hilo === null && <Anterior key={`anterior-${elegido.id}`} puente={puente} proyecto={elegido} alCambiar={releer} />}
      {/* Con `key`: una confirmación abierta nunca cambia de proyecto por debajo. */}
      <Datos key={alcance.proyecto ?? "todos"} puente={puente} proyectos={elegido ? [elegido] : proyectos} unico={elegido ?? null} alBorrar={releer} />
    </div>
  );
}

type PropsDatos = { puente: Puente; proyectos: Proyecto[]; unico: Proyecto | null; alBorrar: () => void };

/** Qué se guarda, la pausa de cada proyecto y el borrado. */
function Datos({ puente, proyectos, unico, alBorrar }: PropsDatos) {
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
    <footer>
      {proyectos.map((p) => (
        <div key={p.id} className="consumo-pausa">
          <div className="consumo-fila">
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
            <span aria-hidden="true">{t.medir(p.nombre)}</span>
          </div>
          {pausas[p.id] && <p role="status">{t.enPausa(p.nombre)}</p>}
        </div>
      ))}
      {error && (
        <div role="alert" className="consumo-fila">
          {t.fallo} {error}
          {proyectos.some((p) => pausas[p.id] === undefined) && <Boton onClick={() => setIntento(intento + 1)}>{textos.fallo.reintentar}</Boton>}
        </div>
      )}
      <div className="consumo-fila">
        <Lock size={14} aria-hidden="true" />
        <span>{t.local}</span>
        <details>
          <summary>{t.queSeGuarda}</summary>
          <p>{t.queSeGuardaDetalle}</p>
        </details>
        <Boton className="consumo-borrar" onClick={() => setPreguntando(true)}>
          {t.borrar}
        </Boton>
      </div>
      {preguntando && (
        <div role="alertdialog" aria-label={t.borrarPregunta} className="consumo-seguro">
          <strong>{t.borrarPregunta}</strong>
          <p>
            {t.borrarQue(unico?.nombre ?? null)} {t.borrarAviso}
          </p>
          <div className="consumo-fila">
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
      )}
      {borrado && <p role="status">{t.borrado}</p>}
    </footer>
  );
}
