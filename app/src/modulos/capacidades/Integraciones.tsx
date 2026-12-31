import { Plus } from "lucide-react";
import { Fragment, useCallback, useEffect, useRef, useState } from "react";
import type { Capacidad, ClaseDeHallazgo, Conector, ConectorDeCuenta, EnTuEquipo, FichaConector, Ia, SinCuenta, Skill } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";
import { preguntarCuentas } from "./cuenta";
import { DetalleConector, DetalleSkill } from "./Detalle";
import { FormularioConector } from "./FormularioConector";
import { contar, LoQueTrae } from "./LoQueTrae";
import "./integraciones.css";

const t = textos.integraciones;

type Props = {
  puente: Puente;
  proyecto: number;
  /** Las que el proyecto permite. */
  ias: Ia[];
  /** Las que están en este equipo, trabajen o no en el proyecto. */
  instaladas: Ia[];
  apagadas: boolean;
  alVerGuia: () => void;
};
type Panel = { que: "nuevo"; ficha?: FichaConector } | { que: "editar"; id: number } | { que: "conector"; id: number } | { que: "skill"; id: number } | { que: "trae"; ia: Ia };

/** Se usa con `key` del proyecto. */
export function Integraciones({ puente, proyecto, ias, instaladas, apagadas, alVerGuia }: Props) {
  const [conectores, setConectores] = useState<Conector[] | null>(null);
  const [skills, setSkills] = useState<Skill[]>([]);
  const [hallado, setHallado] = useState<EnTuEquipo[] | null>(null);
  const [cuenta, setCuenta] = useState<ConectorDeCuenta[]>([]);
  /** De quiénes no se pudo saber qué hay en su cuenta. `null`: no se ha preguntado. */
  const [sinSaber, setSinSaber] = useState<[Ia, SinCuenta][] | null>(null);
  const [preguntando, setPreguntando] = useState(false);
  /** Agentes que se trajeron desde esta pantalla. */
  const [traidos, setTraidos] = useState<string[]>([]);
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
      Promise.all([puente.conectores(proyecto), puente.skills(proyecto), puente.deCuenta(proyecto)]).then(([c, s, d]) => {
        setConectores(c);
        setSkills(s);
        setCuenta(d);
      }),
    [puente, proyecto],
  );
  useEffect(() => void releer().catch(decir), [releer, decir]);
  const buscar = useCallback(() => puente.enTuEquipo(proyecto).then(setHallado), [puente, proyecto]);
  useEffect(() => void buscar().catch(decir), [buscar, decir]);

  /** Lo de las cuentas y, con lo que sus programas acaban de bajar, lo del equipo. */
  const revisar = useCallback(
    async (otraVez: boolean) => {
      setPreguntando(true);
      try {
        setSinSaber(await preguntarCuentas(puente, otraVez));
        await Promise.all([releer(), buscar()]);
      } catch (e) {
        decir(e);
      }
      setPreguntando(false);
    },
    [puente, releer, buscar, decir],
  );
  useEffect(() => {
    if (!apagadas) void revisar(false);
  }, [revisar, apagadas]);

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

  /** Lo que hay en su cuenta, o por qué no se sabe. */
  const dichoDeCuenta = (ia: Ia, cosas: { clase: ClaseDeHallazgo }[]) => {
    const servicio = t.servicios[ia];
    if (!servicio) return t.noDice[ia];
    const falta = sinSaber?.find(([cual]) => cual === ia)?.[1];
    // Lo que ya se sabía se sigue viendo mientras se pregunta otra vez.
    const que = falta ? t.faltan[falta] : contar(cosas) || (preguntando ? t.preguntando : sinSaber ? t.cuentaVacia : t.sinRevisar);
    return t.enSuCuenta(servicio, que);
  };

  /** La IA, cuánto trae y su nudo en su propia columna. */
  const filaDe = (ia: Ia) => {
    const suyas = hallado?.filter((h) => h.ia === ia) ?? [];
    const abierta = panel?.que === "trae" && panel.ia === ia;
    const llega = suyas.some((h) => h.llega === "Sola" || h.llega === "Dada");
    const [enCuenta, enEquipo] = [true, false].map((deCuenta) => suyas.filter((h) => h.cuenta === deCuenta && h.llega !== "Apagada"));
    const conectoresSuyos = cuenta.filter((c) => c.ia === ia).map(() => ({ clase: "Conector" as const }));
    return (
      <Fragment key={`trae-${ia}`}>
        <button type="button" className="integracion" data-origen={`trae-${ia}`} aria-expanded={abierta} onClick={() => ver(abierta ? null : { que: "trae", ia }, `trae-${ia}`)}>
          <strong>{textos.ias[ia]}</strong>
          <small>{!hallado ? t.buscandoEquipo : contar(enEquipo!) ? t.enEquipo(contar(enEquipo!)) : t.nadaTrae}</small>
          <small>{dichoDeCuenta(ia, [...conectoresSuyos, ...enCuenta!])}</small>
          {!ias.includes(ia) && <small>{t.noTrabaja}</small>}
        </button>
        {ias.map((otra) => (
          <span key={otra} className={["uso", `ia-${otra}`, otra === ia && llega && "lista"].filter(Boolean).join(" ")}>
            {otra === ia && llega && (
              <>
                <span aria-hidden="true" />
                {t.lista}
              </>
            )}
          </span>
        ))}
      </Fragment>
    );
  };

  const conector = panel && (panel.que === "conector" || panel.que === "editar") ? conectores?.find((c) => c.id === panel.id) : undefined;
  const skill = panel?.que === "skill" ? skills.find((s) => s.id === panel.id) : undefined;
  const comun = { ocupado, error };
  const tiene = (h: EnTuEquipo) => {
    // Al traerla queda con su nombre, sin el del plugin.
    const suelto = h.nombre.slice(h.nombre.indexOf(":") + 1);
    if (h.clase === "Skill") return skills.some((s) => s.nombre === suelto);
    if (h.clase === "Agente") return traidos.includes(h.nombre);
    return !!conectores?.some((c) => c.ficha.nombre === (h.ficha?.nombre ?? h.nombre));
  };

  return (
    <section className="integraciones" aria-label={t.titulo}>
      <div className="integraciones-lista">
        <header>
          <div>
            <h1>{t.titulo}</h1>
            <p>{t.detalle}</p>
          </div>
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
        {/* Con un panel abierto, el error se dice ahí. */}
        {error && !panel && <p role="alert">{error}</p>}
        {conectores && (
          <div className="integraciones-tabla" style={{ gridTemplateColumns: `minmax(240px, 1fr) repeat(${ias.length}, minmax(104px, 132px))` }}>
            <span />
            {ias.map((ia) => (
              <span key={ia} className={`integraciones-ia ia-${ia}`}>
                <span className="punto" aria-hidden="true" /> {textos.ias[ia]}
              </span>
            ))}
            <div className="integraciones-hallada">
              <h2>
                {t.yaTrae} <small>{t.yaTraeDetalle}</small>
              </h2>
              <Boton aria-disabled={preguntando} onClick={() => !preguntando && void revisar(true)}>
                {t.revisar}
              </Boton>
            </div>
            {tramos}
            {[...ias, ...instaladas.filter((ia) => !ias.includes(ia))].map(filaDe)}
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
        panel?.que === "trae" && (
          <LoQueTrae
            key={panel.ia}
            ia={panel.ia}
            cosas={hallado?.filter((h) => h.ia === panel.ia) ?? []}
            cuenta={cuenta.filter((c) => c.ia === panel.ia)}
            buscada={!!sinSaber && !preguntando}
            falta={sinSaber?.find(([ia]) => ia === panel.ia)?.[1] ?? null}
            preguntando={preguntando}
            aqui={ias.includes(panel.ia)}
            tiene={tiene}
            {...comun}
            alConfigurar={(ficha) => ver({ que: "nuevo", ficha })}
            alTraer={(h) =>
              void pedir(t.guardando, async () => {
                if (h.clase !== "Agente") return puente.sumarHallada(proyecto, h.ia, h.nombre, ias);
                await puente.traerAgente(proyecto, h.ia, h.nombre);
                setTraidos((antes) => [...antes, h.nombre]);
              })
            }
            alVerGuia={alVerGuia}
            alUsarDeCuenta={(c) => void pedir(t.guardando, () => puente.usarDeCuenta(proyecto, c.ia, c.id, !c.usa))}
            alCerrar={() => ver(null)}
          />
        )
      )}
    </section>
  );
}
