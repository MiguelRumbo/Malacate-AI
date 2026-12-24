import { useEffect, useState, type FormEvent } from "react";
import type { Cita, Modo, Programa, Proyecto, Quien } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Menu, type Opcion } from "../../ui/Menu";
import { Pestanas } from "../../ui/Pestanas";
import { comoFecha, comoHora, SEMANA } from "./cuando";
import type { Equipo } from "./useAgenda";

const t = textos.agenda;
const CADA = (["Dias", "Fecha"] as const).map((id) => ({ id, nombre: t.cada[id] }));

export function explicarAgenda(error: unknown): string {
  const errores: Record<string, string> = t.errores;
  return errores[(error as { tipo?: string } | null)?.tipo ?? ""] ?? explicar(error);
}

const deId = (id: string): Quien => {
  const [tipo, dato] = id.split(" ");
  return tipo === "Agente" || tipo === "Pipeline" ? { tipo, dato: Number(dato) } : { tipo: "Reparto" };
};
const aId = (q: Quien) => (q.tipo === "Reparto" ? q.tipo : `${q.tipo} ${q.dato}`);

/** «9:05» o «09:05» en minutos. `null`: no es una hora. */
function minutosDe(texto: string) {
  const [, h, m] = /^\s*(\d{1,2}):(\d{2})\s*$/.exec(texto) ?? [];
  return h !== undefined && m !== undefined && Number(h) < 24 && Number(m) < 60 ? Number(h) * 60 + Number(m) : null;
}

type Props = {
  puente: Puente;
  proyectos: Proyecto[];
  proyecto: number | null;
  /** `null`: una nueva. */
  cita: Cita | null;
  equipos: Record<number, Equipo>;
  modosDe: (proyecto: Proyecto) => Modo[];
  conPipelines: boolean;
  encendida: boolean;
  alAcabar: () => void;
};

export function Programar({ puente, proyectos, proyecto: inicial, cita, equipos, modosDe, conPipelines, encendida, alAcabar }: Props) {
  const antes = cita?.programa;
  const [cual, setCual] = useState(cita?.proyecto ?? inicial ?? proyectos[0]!.id);
  const proyecto = proyectos.find((p) => p.id === cual) ?? proyectos[0]!;
  const [titulo, setTitulo] = useState(antes?.titulo ?? "");
  const [objetivo, setObjetivo] = useState(antes?.objetivo ?? "");
  const [quien, setQuien] = useState<Quien>(antes?.quien ?? { tipo: "Reparto" });
  const modos: Modo[] = modosDe(proyecto).filter((m) => m !== "SinFreno");
  // Sin nadie delante, lo prudente es que solo mire.
  const [pedido, setModo] = useState<Modo>(antes?.modo ?? "Plan");
  const modo = modos.length && !modos.includes(pedido) ? modos[0]! : pedido;
  const [repositorio, setRepositorio] = useState(antes?.repositorio ?? null);
  const [cada, setCada] = useState(antes?.cuando.tipo ?? "Dias");
  const [dias, setDias] = useState(antes?.cuando.tipo === "Dias" ? antes.cuando.dato : [1, 2, 3, 4, 5]);
  const [fecha, setFecha] = useState(() => (antes?.cuando.tipo === "Fecha" ? antes.cuando.dato : comoFecha(new Date(Date.now() + 86_400_000))));
  const [hora, setHora] = useState(comoHora(antes?.hora ?? 9 * 60));
  const [sinGit, setSinGit] = useState(false);
  const [quitando, setQuitando] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);

  useEffect(() => {
    let vivo = true;
    setSinGit(false);
    // Cada trabajo abre su copia. Si no se puede saber, lo dirá al empezar.
    void puente
      .hiloPrincipal(proyecto.id)
      .then((h) => puente.entorno(h.id))
      .then((e) => vivo && setSinGit(!e.git && !proyecto.otros.length), () => {});
    return () => void (vivo = false);
  }, [puente, proyecto]);

  const { agentes, pipelines } = equipos[proyecto.id] ?? { agentes: [], pipelines: [] };
  const opciones: Opcion[] = [
    { id: "Reparto", nombre: t.laQueToque, detalle: t.laQueToqueDetalle },
    ...agentes.filter((a) => a.encendido || aId(quien) === `Agente ${a.id}`).map((a) => ({ id: `Agente ${a.id}`, nombre: a.ficha.nombre, detalle: textos.tareas[a.ficha.tarea], grupo: textos.agentes.titulo })),
    ...(conPipelines ? pipelines : []).map((p) => ({ id: `Pipeline ${p.id}`, nombre: p.receta.nombre, detalle: t.hasta(p.sin_parar), grupo: textos.pipelines.pestana })),
  ];
  const pipeline = quien.tipo === "Pipeline" ? pipelines.find((p) => p.id === quien.dato) : undefined;
  const minutos = minutosDe(hora);
  const listo = !ocupado && !sinGit && titulo.trim() !== "" && objetivo.trim() !== "" && minutos !== null && (cada === "Fecha" ? fecha !== "" : dias.length > 0);

  async function hacer(accion: () => Promise<unknown>) {
    setOcupado(true);
    setError(null);
    try {
      await accion();
      alAcabar();
    } catch (e) {
      setError(explicarAgenda(e));
      setOcupado(false);
    }
  }

  function guardar(e: FormEvent) {
    e.preventDefault();
    if (!listo) return;
    const programa: Programa = { titulo: titulo.trim(), objetivo, quien, modo, repositorio, hora: minutos, cuando: cada === "Dias" ? { tipo: "Dias", dato: dias } : { tipo: "Fecha", dato: fecha } };
    void hacer(() => (cita ? puente.cambiarCita(cita.id, programa) : puente.crearCita(proyecto.id, programa)));
  }

  return (
    <form className="programar" aria-labelledby="programar-titulo" onSubmit={guardar}>
      <h1 id="programar-titulo">{cita ? t.cambiar : t.programar}</h1>
      {!cita && proyectos.length > 1 && (
        <div className="campo">
          <span>{t.proyecto}</span>
          <Menu
            etiqueta={t.proyecto}
            valor={String(proyecto.id)}
            opciones={proyectos.map((p) => ({ id: String(p.id), nombre: p.nombre }))}
            alElegir={(id) => {
              setCual(Number(id));
              // Son de cada proyecto.
              setQuien({ tipo: "Reparto" });
              setRepositorio(null);
            }}
          />
        </div>
      )}
      {sinGit && <p className="agenda-aviso">{textos.abrirHilo.sinGitDetalle}</p>}
      <label className="campo">
        <span>{textos.abrirHilo.titulo}</span>
        <input type="text" value={titulo} maxLength={70} placeholder={t.ejemploTitulo} onChange={(e) => setTitulo(e.target.value)} />
      </label>
      <label className="campo">
        <span>{t.que}</span>
        <textarea rows={4} value={objetivo} maxLength={8000} placeholder={t.ejemploQue} onChange={(e) => setObjetivo(e.target.value)} />
      </label>
      {proyecto.otros.length > 0 && (
        <div className="campo">
          <span>{textos.repositorios.cual}</span>
          <Menu
            etiqueta={textos.repositorios.cual}
            valor={repositorio ?? ""}
            opciones={[proyecto.carpeta, ...proyecto.otros].map((c, i) => ({ id: i ? c : "", nombre: c.split(/[\\/]/).at(-1)!, detalle: visible(c) }))}
            alElegir={(c) => setRepositorio(c || null)}
          />
        </div>
      )}
      <div className="campo">
        <span>{textos.agentes.cual}</span>
        <Menu etiqueta={textos.agentes.cual} valor={aId(quien)} opciones={opciones} alElegir={(id) => setQuien(deId(id))} />
      </div>
      <div className="campo">
        <span>{textos.pipelines.modo}</span>
        <Pestanas juntas etiqueta={textos.pipelines.modo} opciones={modos.map((id) => ({ id, nombre: textos.modos[id].nombre }))} valor={modo} alElegir={setModo} />
        <small>{textos.modos[modo].detalle}</small>
      </div>
      <div className="campo">
        <span>{t.cuando}</span>
        <Pestanas juntas etiqueta={t.cuando} opciones={CADA} valor={cada} alElegir={setCada} />
      </div>
      <div className="programar-hora">
        {cada === "Dias" ? (
          <div role="group" aria-label={t.queDias}>
            {SEMANA.map((d) => (
              <button key={d} type="button" aria-label={t.dias[d]} title={t.dias[d]} aria-pressed={dias.includes(d)} onClick={() => setDias(dias.includes(d) ? dias.filter((x) => x !== d) : [...dias, d])}>
                {t.inicial[d]}
              </button>
            ))}
          </div>
        ) : (
          <label className="campo">
            <span className="solo-lectores">{t.fecha}</span>
            <input type="date" value={fecha} min={comoFecha(new Date())} onChange={(e) => setFecha(e.target.value)} />
          </label>
        )}
        <label className="campo">
          <span className="solo-lectores">{t.hora}</span>
          <input type="text" inputMode="numeric" value={hora} maxLength={5} placeholder="9:00" aria-invalid={minutos === null} onChange={(e) => setHora(e.target.value)} />
        </label>
      </div>
      {minutos === null && <p role="alert">{t.malaHora}</p>}
      <p>
        {t.gasta(pipeline?.sin_parar ?? 1)} {t.nunca} {t.abierta}
      </p>
      {error && <p role="alert">{error}</p>}
      <div className="campo-acciones">
        <Boton type="submit" variante="principal" disabled={!listo}>
          {cita ? textos.agentes.guardar : t.programar}
        </Boton>
        <Boton disabled={ocupado} onClick={alAcabar}>
          {textos.proyectos.cancelar}
        </Boton>
        {cita && encendida && (
          <Boton disabled={ocupado} title={t.ahoraDetalle} onClick={() => void hacer(() => puente.empezarCita(cita.id))}>
            {t.ahora}
          </Boton>
        )}
        {cita && !quitando && (
          <Boton disabled={ocupado} onClick={() => setQuitando(true)}>
            {textos.agentes.quitar}
          </Boton>
        )}
      </div>
      {cita && quitando && (
        <div className="programar-quitar" role="group" aria-label={t.seguro}>
          <span>{t.seguro}</span>
          <Boton autoFocus onClick={() => setQuitando(false)}>
            {textos.agentes.no}
          </Boton>
          <Boton variante="grana" onClick={() => void hacer(() => puente.quitarCita(cita.id))}>
            {textos.agentes.si}
          </Boton>
        </div>
      )}
    </form>
  );
}
