import { FolderInput, Plug, Plus, RefreshCw, Search } from "lucide-react";
import { useCallback, useEffect, useState, type ReactNode } from "react";
import type { Capacidad, Conector, ConectorDeCuenta, EnTuEquipo, FichaConector, Ia, SinCuenta, Skill } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Mas } from "../../ui/Mas";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Tarjeta } from "../../ui/Tarjeta";
import { preguntarCuentas } from "./cuenta";
import { DetalleConector, DetalleDeCuenta, DetalleSkill } from "./Detalle";
import { FormularioConector } from "./FormularioConector";
import { DetalleHallado, nombreSuelto } from "./Hallado";
import { LoQueTrae } from "./LoQueTrae";
import "./integraciones.css";

const t = textos.integraciones;
const FILTROS = ["todo", "Conector", "Skill", "Complemento", "Agente"] as const;
const plano = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

type Props = {
  puente: Puente;
  marco: Marco;
  aparte: ReactNode;
  proyecto: number;
  /** Las que el proyecto permite. */
  ias: Ia[];
  /** Las que están en este equipo, trabajen o no en el proyecto. */
  instaladas: Ia[];
  apagadas: boolean;
  alVerGuia: (ia: Ia) => void;
};
type Panel = { que: "nuevo"; ficha?: FichaConector } | { que: "editar"; id: number } | { que: "fila"; clave: string } | { que: "trae"; ia: Ia };
/** `lista`: la tiene y funciona. `falta`: se le dio y todavía no abre. */
type Nudo = "lista" | "falta";
type Fila = { clave: string; clase: (typeof FILTROS)[number] | "Instrucciones"; nombre: string; que: string; nudos: Partial<Record<Ia, Nudo>>; hallados?: EnTuEquipo[] };

/** Lo que cada IA puede usar, venga de donde venga. Se usa con `key` del proyecto. */
export function Integraciones({ puente, marco, aparte, proyecto, ias, instaladas, apagadas, alVerGuia }: Props) {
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
  const [filtro, setFiltro] = useState<(typeof FILTROS)[number]>("todo");
  const [busca, setBusca] = useState<string | null>(null);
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
  const ver = (nuevo: Panel | null) => {
    setError(null);
    setPanel(nuevo);
  };

  const repartir = (cual: Capacidad, suyas: Ia[]) => (ia: Ia) => void pedir(t.guardando, () => puente.repartirCapacidad(proyecto, cual, suyas.includes(ia) ? suyas.filter((x) => x !== ia) : [...suyas, ia]));
  const quitar = (cual: Capacidad) =>
    void pedir(t.guardando, async () => {
      await puente.quitarCapacidad(cual);
      setPanel(null);
    });
  const tiene = (h: EnTuEquipo) => {
    // Al traerla queda con su nombre, sin el del plugin.
    const suelto = h.nombre.slice(h.nombre.indexOf(":") + 1);
    if (h.clase === "Skill") return skills.some((s) => s.nombre === suelto);
    if (h.clase === "Agente") return traidos.includes(h.nombre);
    return !!conectores?.some((c) => c.ficha.nombre === (h.ficha?.nombre ?? h.nombre));
  };

  const servicio = (ia: Ia) => t.servicios[ia] ?? textos.ias[ia];
  const entre = (suyas: Ia[], como: Nudo) => Object.fromEntries(suyas.map((ia) => [ia, como])) as Fila["nudos"];
  // Cada complemento es una fila con sus partes adentro; lo suelto que traen varias IAs es una sola.
  const grupos = new Map<string, EnTuEquipo[]>();
  for (const h of hallado ?? []) {
    if (!h.plugin && h.clase !== "Complemento" && h.clase !== "Agente" && tiene(h)) continue;
    const clave = h.plugin ? `p ${h.plugin}` : h.clase === "Complemento" ? `p ${h.nombre}` : `${h.clase} ${h.nombre}`;
    grupos.set(clave, [...(grupos.get(clave) ?? []), h]);
  }
  const filas: Fila[] = [
    ...(conectores ?? []).map((c): Fila => ({ clave: `c${c.id}`, clase: "Conector", nombre: c.ficha.nombre, que: c.estado.tipo === "Apagado" ? t.apagado : t.loTuyo, nudos: entre(c.ias, c.estado.tipo === "Listo" ? "lista" : "falta") })),
    ...cuenta.map((c): Fila => ({ clave: `u${c.ia} ${c.id}`, clase: "Conector", nombre: visible(c.nombre), que: t.skillsDeCuenta(servicio(c.ia)), nudos: c.usa ? { [c.ia]: c.listo ? "lista" : "falta" } : {} })),
    ...skills.map((s): Fila => ({ clave: `s${s.id}`, clase: "Skill", nombre: s.nombre, que: t.skillTuya, nudos: entre(s.ias, "lista") })),
    ...[...grupos].map(([clave, cosas]): Fila => {
      const uno = cosas[0]!;
      const deGrupo = clave.startsWith("p ");
      const clase = deGrupo ? "Complemento" : uno.clase;
      const llega = cosas.filter((h) => h.llega === "Sola" || h.llega === "Dada").map((h) => h.ia);
      return {
        clave,
        clase,
        nombre: deGrupo ? visible(clave.slice(2).split("@")[0]!) : nombreSuelto(uno),
        que: t.suya[clase](clase === "Complemento" || clase === "Instrucciones" ? servicio(uno.ia) : uno.cuenta ? t.tuCuenta(servicio(uno.ia)) : t.esteEquipo),
        nudos: entre(llega, "lista"),
        hallados: cosas,
      };
    }),
  ];
  const buscado = plano(busca?.trim() ?? "");
  const vistas = filas.filter((f) => (filtro === "todo" || f.clase === filtro) && plano(`${f.nombre} ${f.que}`).includes(buscado));
  const listas = filas.filter((f) => Object.values(f.nudos).includes("lista")).length;
  const elegida = panel?.que === "fila" ? filas.find((f) => f.clave === panel.clave) : panel === null ? vistas[0] : undefined;
  const comun = { ocupado, error };
  const conHallados = {
    ...comun,
    tiene,
    alConfigurar: (ficha: FichaConector) => ver({ que: "nuevo", ficha }),
    alTraer: (h: EnTuEquipo) =>
      void pedir(t.guardando, async () => {
        if (h.clase !== "Agente") return puente.sumarHallada(proyecto, h.ia, h.nombre, ias);
        await puente.traerAgente(proyecto, h.ia, h.nombre);
        setTraidos((antes) => [...antes, h.nombre]);
      }),
  };
  const usarDeCuenta = (c: ConectorDeCuenta) => void pedir(t.guardando, () => puente.usarDeCuenta(proyecto, c.ia, c.id, !c.usa));

  function detalle() {
    if (panel?.que === "nuevo" || panel?.que === "editar") {
      const suyo = panel.que === "editar" ? conectores?.find((c) => c.id === panel.id) : undefined;
      const titulo = panel.que === "nuevo" ? t.nuevo : t.editar;
      return (
        <Tarjeta vidrio="denso" className="recorre" titulo={titulo} aria-label={titulo}>
          <FormularioConector
            key={panel.que === "nuevo" ? "nuevo" : panel.id}
            inicial={panel.que === "nuevo" ? panel.ficha : suyo?.ficha}
            {...comun}
            alGuardar={(ficha) =>
              void pedir(t.guardando, async () => {
                const id = panel.que === "editar" ? panel.id : await puente.crearConector(proyecto, ficha, ias);
                if (panel.que === "editar") await puente.cambiarConector(id, ficha);
                setPanel({ que: "fila", clave: `c${id}` });
              })
            }
            alCancelar={() => ver(panel.que === "editar" ? { que: "fila", clave: `c${panel.id}` } : null)}
          />
        </Tarjeta>
      );
    }
    if (panel?.que === "trae")
      return (
        <LoQueTrae
          key={panel.ia}
          ia={panel.ia}
          cosas={hallado?.filter((h) => h.ia === panel.ia) ?? []}
          cuenta={cuenta.filter((c) => c.ia === panel.ia)}
          buscada={!!sinSaber && !preguntando}
          falta={sinSaber?.find(([ia]) => ia === panel.ia)?.[1] ?? null}
          preguntando={preguntando}
          aqui={ias.includes(panel.ia)}
          {...conHallados}
          alVerGuia={() => alVerGuia(panel.ia)}
          alUsarDeCuenta={usarDeCuenta}
          alCerrar={() => ver(null)}
        />
      );
    if (!elegida) return null;
    const { clave } = elegida;
    if (elegida.hallados) return <DetalleHallado key={clave} nombre={elegida.nombre} que={elegida.que} cosas={elegida.hallados} {...conHallados} />;
    const conector = conectores?.find((c) => `c${c.id}` === clave);
    if (conector)
      return (
        <DetalleConector
          key={clave}
          conector={conector}
          ias={ias}
          {...comun}
          alRepartir={repartir({ tipo: "Conector", dato: conector.id }, conector.ias)}
          alEncender={() => void pedir(t.abriendo, () => puente.encenderConector(proyecto, conector.id, conector.ficha))}
          alApagar={() => void pedir(t.guardando, () => puente.apagarConector(conector.id))}
          alEditar={() => ver({ que: "editar", id: conector.id })}
          alQuitar={() => quitar({ tipo: "Conector", dato: conector.id })}
        />
      );
    const skill = skills.find((s) => `s${s.id}` === clave);
    if (skill) return <DetalleSkill key={clave} skill={skill} ias={ias} {...comun} alRepartir={repartir({ tipo: "Skill", dato: skill.id }, skill.ias)} alQuitar={() => quitar({ tipo: "Skill", dato: skill.id })} />;
    const suyo = cuenta.find((c) => `u${c.ia} ${c.id}` === clave);
    return suyo && <DetalleDeCuenta key={clave} conector={suyo} {...comun} alUsar={() => usarDeCuenta(suyo)} />;
  }

  const columnas = { gridTemplateColumns: `minmax(200px, 1fr) repeat(${ias.length}, minmax(88px, 104px))` };
  return (
    <Pantalla
      fija
      {...marco}
      aparte={aparte}
      dato={conectores ? t.listas(listas) : t.titulo}
      detalle={t.detalle}
      acciones={
        <>
          <Mas
            grupos={[
              [{ id: "revisar", nombre: t.revisar, detalle: preguntando ? t.buscandoCuenta : undefined, icono: RefreshCw, apagada: preguntando, alElegir: () => void revisar(true) }],
              [...ias, ...instaladas.filter((ia) => !ias.includes(ia))].map((ia) => ({ id: `trae-${ia}`, nombre: t.trae(textos.ias[ia]), alElegir: () => ver({ que: "trae", ia }) })),
            ]}
          />
          <Mas
            variante="principal"
            rotulo={t.agregar}
            icono={<Plus size={16} aria-hidden="true" />}
            grupos={[
              [
                { id: "conector", nombre: t.conector, detalle: t.conectorDetalle, icono: Plug, alElegir: () => ver({ que: "nuevo" }) },
                { id: "skill", nombre: t.skill, detalle: t.skillDetalle, icono: FolderInput, alElegir: () => void pedir(t.eligiendo, () => puente.elegirSkill(proyecto, ias)) },
              ],
            ]}
          />
        </>
      }
    >
      {apagadas && (
        <div className="vidrio denso aviso-suelto" role="status">
          <p>{t.apagadas}</p>
        </div>
      )}
      <div className="lado-a-lado integraciones">
        <Tarjeta vidrio="denso" className="integraciones-tarjeta">
          <div className="integraciones-filtros">
            {busca === null ? (
              <ul className="fichas" aria-label={t.filtro}>
                {FILTROS.filter((c) => c === "todo" || filas.some((f) => f.clase === c)).map((c) => (
                  <li key={c}>
                    <button type="button" className="ficha" aria-pressed={filtro === c} onClick={() => setFiltro(c)}>
                      {t.filtros[c]}
                    </button>
                  </li>
                ))}
              </ul>
            ) : (
              <input autoFocus type="search" className="entrada" aria-label={t.buscar} placeholder={t.buscar} value={busca} onChange={(e) => setBusca(e.target.value)} onKeyDown={(e) => e.key === "Escape" && setBusca(null)} />
            )}
            <Boton className="boton-icono boton-liso" aria-label={t.buscar} title={t.buscar} aria-pressed={busca !== null} onClick={() => setBusca(busca === null ? "" : null)}>
              <Search size={16} aria-hidden="true" />
            </Boton>
          </div>
          <div className="integraciones-cabeza" style={columnas}>
            <span />
            {ias.map((ia) => {
              const falta = sinSaber?.find(([cual]) => cual === ia)?.[1];
              return (
                <button key={ia} type="button" className={`ia-${ia} ${falta ? "falta" : ""}`} title={falta ? t.noSePudo[falta](textos.ias[ia]) : t.trae(textos.ias[ia])} aria-label={t.trae(textos.ias[ia])} onClick={() => ver({ que: "trae", ia })}>
                  <span className="punto" aria-hidden="true" /> {textos.ias[ia]}
                </button>
              );
            })}
          </div>
          {!conectores && !error && <p role="status">{textos.hilo.cargando}</p>}
          {filas.length > 0 && !vistas.length && <p>{t.sinCoincidencias}</p>}
          <ul className="integraciones-tabla recorre">
            {vistas.map((f) => (
              <li key={f.clave}>
                <button type="button" style={columnas} aria-current={elegida?.clave === f.clave || undefined} onClick={() => ver({ que: "fila", clave: f.clave })}>
                  <span className="renglon-texto">
                    <span>{f.nombre}</span>
                    <small>{f.que}</small>
                  </span>
                  {ias.map((ia) => (
                    <span key={ia} className={`uso ia-${ia} ${f.nudos[ia] ?? ""}`}>
                      {f.nudos[ia] && <span className="solo-lectores">{t.tieneIa(textos.ias[ia], t[f.nudos[ia]])}</span>}
                    </span>
                  ))}
                </button>
              </li>
            ))}
          </ul>
        </Tarjeta>
        {error && !elegida && !panel ? (
          <Tarjeta>
            <p role="alert">{error}</p>
          </Tarjeta>
        ) : (
          detalle()
        )}
      </div>
    </Pantalla>
  );
}
