import { Plus, Search } from "lucide-react";
import { Fragment, useCallback, useEffect, useRef, useState } from "react";
import type { Capacidad, Conector, EnTuEquipo, FichaConector, Ia, Skill } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";
import { DetalleConector, DetalleSkill } from "./Detalle";
import { FormularioConector } from "./FormularioConector";
import { YaLoTienes } from "./YaLoTienes";
import "./integraciones.css";

const t = textos.integraciones;

type Props = {
  puente: Puente;
  proyecto: number;
  /** Las que el proyecto permite. */
  ias: Ia[];
  apagadas: boolean;
  libre: boolean;
};
type Panel = { que: "nuevo"; ficha?: FichaConector } | { que: "editar"; id: number } | { que: "conector"; id: number } | { que: "skill"; id: number } | { que: "equipo" };

/** Se usa con `key` del proyecto. */
export function Integraciones({ puente, proyecto, ias, apagadas, libre }: Props) {
  const [conectores, setConectores] = useState<Conector[] | null>(null);
  const [skills, setSkills] = useState<Skill[]>([]);
  const [hallado, setHallado] = useState<EnTuEquipo[] | null>(null);
  const [panel, setPanel] = useState<Panel | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState<string | null>(null);

  const decir = useCallback((e: unknown) => {
    const { tipo, dato } = e as { tipo?: string; dato?: string };
    const errores: Record<string, string> = t.errores;
    setError(tipo === "VariableInvalida" ? t.variableInvalida(dato ?? "") : tipo === "ConEnlaces" ? t.conEnlaces(dato ?? "") : (errores[tipo ?? ""] ?? explicar(e)));
  }, []);
  const releer = useCallback(
    () =>
      Promise.all([puente.conectores(proyecto), puente.skills(proyecto)]).then(([c, s]) => {
        setConectores(c);
        setSkills(s);
      }),
    [puente, proyecto],
  );
  useEffect(() => void releer().catch(decir), [releer, decir]);

  /** `haciendo`: lo que se dice mientras dura. */
  async function pedir(haciendo: string, accion: () => Promise<unknown>) {
    if (ocupado) return;
    setOcupado(haciendo);
    setError(null);
    try {
      await accion();
      await releer();
    } catch (e) {
      decir(e);
      if (["NoExiste", "Cambio"].includes((e as { tipo?: string }).tipo ?? "")) await releer().catch(decir);
    }
    setOcupado(null);
  }

  // Al cerrar el panel, el foco vuelve a la fila que lo abrió.
  const origen = useRef<string | null>(null);
  const ver = (nuevo: Panel | null, desde?: string) => {
    if (desde) origen.current = desde;
    setError(null);
    setPanel(nuevo);
    if (!nuevo && origen.current) document.querySelector<HTMLElement>(`[data-origen="${origen.current}"]`)?.focus();
  };

  const alternar = (cual: Capacidad, suyas: Ia[], ia: Ia) =>
    void pedir(t.guardando, () => puente.repartirCapacidad(proyecto, cual, suyas.includes(ia) ? suyas.filter((x) => x !== ia) : [...suyas, ia]));

  const quitar = (cual: Capacidad) =>
    void pedir(t.guardando, async () => {
      await puente.quitarCapacidad(cual);
      setPanel(null);
    });

  const fila = (cual: Capacidad, nombre: string, detalle: string, suyas: Ia[], lista: boolean) => {
    const llave = `${cual.tipo}-${cual.dato}`;
    const abierta = panel && "id" in panel && panel.id === cual.dato && (cual.tipo === "Skill") === (panel.que === "skill");
    return (
      <Fragment key={llave}>
        <button
          type="button"
          className="integracion"
          data-origen={llave}
          aria-expanded={!!abierta}
          onClick={() => ver(abierta ? null : { que: cual.tipo === "Skill" ? "skill" : "conector", id: cual.dato }, llave)}
        >
          <strong>{nombre}</strong>
          <small>{detalle}</small>
        </button>
        {ias.map((ia) => {
          const suya = suyas.includes(ia);
          const estado = !suya ? t.sinUsar : lista ? t.lista : t.falta;
          return (
            <button
              key={ia}
              type="button"
              aria-pressed={suya}
              aria-label={t.usa(textos.ias[ia], nombre, estado)}
              className={["uso", `ia-${ia}`, suya && (lista ? "lista" : "falta")].filter(Boolean).join(" ")}
              onClick={() => alternar(cual, suyas, ia)}
            >
              <span aria-hidden="true" />
              {estado}
            </button>
          );
        })}
      </Fragment>
    );
  };

  /** Un renglón sin nada que usar: el hilo de cada IA sigue de largo. */
  const tramos = ias.map((ia) => <span key={ia} aria-hidden="true" className={`uso ia-${ia}`} />);

  const conector = panel && (panel.que === "conector" || panel.que === "editar") ? conectores?.find((c) => c.id === panel.id) : undefined;
  const skill = panel?.que === "skill" ? skills.find((s) => s.id === panel.id) : undefined;
  const comun = { ocupado, error };

  return (
    <section className="integraciones" aria-label={t.titulo}>
      <div className="integraciones-lista">
        <header>
          <div>
            <h1>{t.titulo}</h1>
            <p>{t.detalle}</p>
          </div>
          <Boton
            data-origen="buscar"
            onClick={() => {
              ver({ que: "equipo" }, "buscar");
              void pedir(t.buscando, async () => setHallado(await puente.enTuEquipo()));
            }}
          >
            <Search size={15} aria-hidden="true" /> {t.buscar}
          </Boton>
          <Menu
            etiqueta={t.agregar}
            rotulo={t.agregar}
            icono={<Plus size={16} aria-hidden="true" />}
            valor=""
            opciones={[
              { id: "conector", nombre: t.conector, detalle: t.conectorDetalle },
              { id: "skill", nombre: t.skill, detalle: t.skillDetalle },
            ]}
            alElegir={(id) => (id === "conector" ? ver({ que: "nuevo" }) : void pedir(t.eligiendo, () => puente.elegirSkill(proyecto, ias)))}
          />
        </header>
        {apagadas && <p role="status">{t.apagadas}</p>}
        {libre && <p role="status">{t.libre}</p>}
        {/* Con un panel abierto, el error se dice ahí. */}
        {error && !panel && <p role="alert">{error}</p>}
        {conectores && (
          <div className="integraciones-tabla" style={{ gridTemplateColumns: `minmax(0, 1fr) repeat(${ias.length}, 132px)` }}>
            <span />
            {ias.map((ia) => (
              <span key={ia} className={`integraciones-ia ia-${ia}`}>
                <span className="punto" aria-hidden="true" /> {textos.ias[ia]}
              </span>
            ))}
            <h2>
              {t.conectores} <small>{t.conectoresDetalle}</small>
            </h2>
            {tramos}
            {conectores.map((c) => fila({ tipo: "Conector", dato: c.id }, c.ficha.nombre, c.estado.tipo === "Apagado" ? t.apagado : c.ficha.para_que || t.herramientas(c.herramientas.length), c.ias, c.estado.tipo === "Listo"))}
            {!conectores.length && (
              <>
                <p>{t.sinConectores}</p>
                {tramos}
              </>
            )}
            <h2>
              {t.skills} <small>{t.skillsDetalle}</small>
            </h2>
            {tramos}
            {skills.map((s) => fila({ tipo: "Skill", dato: s.id }, s.nombre, s.detalle, s.ias, true))}
            {!skills.length && (
              <>
                <p>{t.sinSkills}</p>
                {tramos}
              </>
            )}
          </div>
        )}
      </div>
      {panel && (panel.que === "nuevo" || (panel.que === "editar" && conector)) ? (
        <aside className="integraciones-panel" aria-label={panel.que === "nuevo" ? t.nuevo : t.editar}>
          <h2>{panel.que === "nuevo" ? t.nuevo : t.editar}</h2>
          <FormularioConector
            key={panel.que === "nuevo" ? "nuevo" : panel.id}
            inicial={panel.que === "nuevo" ? panel.ficha : conector?.ficha}
            {...comun}
            alGuardar={(ficha) =>
              void pedir(t.guardando, async () => {
                const id = panel.que === "editar" ? panel.id : await puente.crearConector(proyecto, ficha, ias);
                if (panel.que === "editar") await puente.cambiarConector(id, ficha);
                setPanel({ que: "conector", id });
              })
            }
            alCancelar={() => ver(panel.que === "editar" ? { que: "conector", id: panel.id } : null)}
          />
        </aside>
      ) : conector ? (
        <DetalleConector
          key={conector.id}
          conector={conector}
          {...comun}
          alEncender={() => void pedir(t.abriendo, () => puente.encenderConector(proyecto, conector.id, conector.ficha))}
          alApagar={() => void pedir(t.guardando, () => puente.apagarConector(conector.id))}
          alEditar={() => ver({ que: "editar", id: conector.id })}
          alQuitar={() => quitar({ tipo: "Conector", dato: conector.id })}
        />
      ) : skill ? (
        <DetalleSkill key={skill.id} skill={skill} {...comun} alQuitar={() => quitar({ tipo: "Skill", dato: skill.id })} />
      ) : (
        panel?.que === "equipo" && (
          <YaLoTienes
            hallado={hallado}
            tiene={(h) => (h.clase === "Skill" ? skills.some((s) => s.nombre === h.nombre) : !!conectores?.some((c) => c.ficha.nombre === (h.ficha?.nombre ?? h.nombre)))}
            {...comun}
            alConfigurar={(ficha) => ver({ que: "nuevo", ficha })}
            alTraer={(h) => void pedir(t.guardando, () => puente.sumarHallada(proyecto, h.ia, h.nombre, ias))}
            alCerrar={() => ver(null)}
          />
        )
      )}
    </section>
  );
}
