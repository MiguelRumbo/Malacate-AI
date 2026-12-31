import { useEffect, useState } from "react";
import type { Afinado, BalancePorNivel, EstadoDelBalanceador, PlanDeAfinar, Proyecto, Tarea } from "../../contratos";
import type { Puente } from "../../puente";
import { explicarBalance as explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Menu } from "../../ui/Menu";

const t = textos.balance;
const TAREAS = Object.keys(textos.tareas) as Tarea[];
const TOPES = [16, 32, 64, 128];
/** La familia que solo trabaja si la persona la pide. */
const APARTE = "fable";

type Props = { puente: Puente; proyecto: Proyecto; alGuardado: (proyecto: Proyecto) => void };

const esfuerzo = (id: string | null) => id && ((textos.esfuerzos.nombres as Record<string, string>)[id] ?? visible(id)).toLowerCase();
const dia = (fecha: string) => new Date(`${fecha}T12:00:00`).toLocaleDateString("es-MX", { day: "numeric", month: "short", year: "numeric" });

/** Qué IA, modelo y esfuerzo tocan según el trabajo, y de dónde sale. Se usa con `key` del proyecto. */
export function Balance({ puente, proyecto, alGuardado }: Props) {
  const { balance } = proyecto.reglas;
  const [tarea, setTarea] = useState<Tarea>("Implementar");
  const [tabla, setTabla] = useState<{ tarea: Tarea; niveles: BalancePorNivel[] } | null>(null);
  const [estado, setEstado] = useState<EstadoDelBalanceador | null>(null);
  const [vuelta, setVuelta] = useState(0);
  const [dicho, setDicho] = useState<string | null>(null);
  const [buscando, setBuscando] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const suya = proyecto.reglas.reparto.find((r) => r.encendida && r.origen !== "Fabrica" && r.tareas.includes(tarea));

  useEffect(() => {
    if (!balance.encendido) return;
    let vivo = true;
    puente.balance(proyecto.id, tarea).then(
      (niveles) => vivo && setTabla({ tarea, niveles }),
      (e) => vivo && setError(explicar(e)),
    );
    puente.estadoDelBalanceador().then((e) => vivo && setEstado(e), () => {});
    return () => void (vivo = false);
  }, [puente, proyecto, balance, tarea, vuelta]);

  async function guardar(cambio: Partial<Proyecto["reglas"]["balance"]>) {
    setError(null);
    try {
      alGuardado(await puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, balance: { ...balance, ...cambio } }));
    } catch (e) {
      setError(explicar(e));
    }
  }

  async function buscar() {
    setBuscando(true);
    setDicho(null);
    setError(null);
    try {
      setDicho((await puente.actualizarBalanceador()) ? t.nuevos : t.iguales);
      setVuelta((v) => v + 1);
    } catch (e) {
      setError(explicar(e));
    }
    setBuscando(false);
  }

  const niveles = tabla?.tarea === tarea ? tabla.niveles : null;
  const apartada = balance.aparte.includes(APARTE);
  return (
    <section aria-label={t.titulo}>
      <h2>{t.titulo}</h2>
      <div className="regla">
        <div className="regla-texto">
          <span>{t.encender}</span>
          <small>{balance.encendido ? t.siEncendido : t.siApagado}</small>
        </div>
        <Interruptor etiqueta={t.encender} encendido={balance.encendido} alCambiar={() => void guardar({ encendido: !balance.encendido })} />
      </div>
      {balance.encendido && (
        <>
          <div className="equipo-botones">
            <Menu etiqueta={t.para} valor={tarea} opciones={TAREAS.map((id) => ({ id, nombre: textos.tareas[id] }))} alElegir={(id) => setTarea(id as Tarea)} />
          </div>
          {suya && <p>{t.mandaRegla(visible(suya.texto))}</p>}
          {!niveles && !error && <p role="status">{t.leyendo}</p>}
          {niveles?.every((n) => !n.opciones.length) && <p>{t.nadie}</p>}
          <ul className="balance" aria-label={t.quien}>
            {niveles?.map(({ nivel, opciones: [una, ...otras] }) =>
              una ? (
                <li key={nivel}>
                  <div>
                    <strong>{t.niveles[nivel].nombre}</strong>
                    <small>{t.niveles[nivel].detalle}</small>
                  </div>
                  <div className={`ia-${una.ia}`}>
                    <span>
                      <span className="punto" aria-hidden="true" /> {textos.ias[una.ia]} · {visible(una.nombre)}
                      {una.esfuerzo && ` · ${esfuerzo(una.esfuerzo)}`}
                    </span>
                    <small>
                      <span>{t.nota(una.nota, una.duda)}</span>
                      <span>{t.sustento[una.sustento]}</span>
                      {una.gasto !== null && <span>{t.gasto(una.gasto)}</span>}
                      {una.casos > 0 && <span>{t.contigo(una.bien, una.casos, una.aprendido)}</span>}
                      {!una.alcanza && <span>{t.noLlega}</span>}
                    </small>
                    {otras.length > 0 && (
                      <details>
                        <summary>{t.otras}</summary>
                        <ol>
                          {otras.map((o) => (
                            <li key={`${o.ia} ${o.modelo} ${o.esfuerzo}`}>
                              {textos.ias[o.ia]} · {visible(o.nombre)}
                              {o.esfuerzo && ` · ${esfuerzo(o.esfuerzo)}`} <small>{[t.nota(o.nota, o.duda), o.gasto !== null && t.gasto(o.gasto)].filter(Boolean).join(" · ")}</small>
                            </li>
                          ))}
                        </ol>
                      </details>
                    )}
                  </div>
                </li>
              ) : null,
            )}
          </ul>
          <div className="balance-pie">
            <label className="opcion">
              <input type="checkbox" checked={apartada} onChange={() => void guardar({ aparte: apartada ? balance.aparte.filter((f) => f !== APARTE) : [...balance.aparte, APARTE] })} />
              <span>
                {t.aparte}
                <small>{t.aparteDetalle}</small>
              </span>
            </label>
            {estado && (
              <details>
                <summary>{t.datos(estado.modelos, dia(estado.fecha))}</summary>
                <p>{t.comoSeLee}</p>
                <ul>
                  {estado.pruebas.map((p) => (
                    <li key={p.id}>
                      {visible(p.nombre)}, {dia(p.fecha)}
                      <small> {visible(p.mide)}. {visible(p.autor)}. {visible(p.fuente)}</small>
                    </li>
                  ))}
                </ul>
                <p>{t.huecos}</p>
              </details>
            )}
            <div className="equipo-botones">
              <Boton disabled={buscando} onClick={() => void buscar()}>
                {buscando ? t.buscando : t.buscar}
              </Boton>
              {dicho && <span role="status">{dicho}</span>}
            </div>
            <Afinar puente={puente} proyecto={proyecto} alAcabar={() => setVuelta((v) => v + 1)} />
          </div>
        </>
      )}
      {error && <p role="alert">{error}</p>}
    </section>
  );
}

/** La prueba con sus IAs: primero se ve qué se mandaría, y solo sale con otro botón. */
function Afinar({ puente, proyecto, alAcabar }: { puente: Puente; proyecto: Proyecto; alAcabar: () => void }) {
  const [tope, setTope] = useState(32);
  const [plan, setPlan] = useState<PlanDeAfinar | null>(null);
  const [van, setVan] = useState<number | null>(null);
  const [parando, setParando] = useState(false);
  const [salida, setSalida] = useState<Afinado | null>(null);
  const [borradas, setBorradas] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const corre = van !== null;

  useEffect(() => puente.escuchar((a) => a.tipo === "Afinando" && setVan((v) => (v === null ? v : Math.max(v, a.dato.van)))), [puente]);

  async function hacer(que: () => Promise<void>) {
    setError(null);
    setBorradas(false);
    await que().catch((e) => setError(explicar(e)));
  }
  const ver = () => hacer(async () => (setSalida(null), setPlan(await puente.planearAfinacion(proyecto.id, tope))));
  const mandar = () =>
    hacer(async () => {
      setVan(0);
      setParando(false);
      try {
        setSalida(await puente.afinarBalanceador(proyecto.id, tope));
        setPlan(null);
        alAcabar();
      } finally {
        setVan(null);
      }
    });

  const lista = (combinaciones: PlanDeAfinar["combinaciones"], conResultado: boolean) => (
    <ol className="balance-probadas">
      {combinaciones.map((c) => (
        <li key={`${c.ia} ${c.modelo} ${c.esfuerzo}`}>
          {textos.ias[c.ia]} · {visible(c.nombre)}
          {c.esfuerzo && ` · ${esfuerzo(c.esfuerzo)}`} {conResultado && <small>{[c.de > 0 && t.acerto(c.bien, c.de), c.fallo && visible(c.fallo)].filter(Boolean).join(" · ")}</small>}
        </li>
      ))}
    </ol>
  );

  return (
    <div className="editor" role="group" aria-label={t.afinar.titulo}>
      <h3>{t.afinar.titulo}</h3>
      <p>{t.afinar.detalle}</p>
      {corre ? (
        <div className="equipo-botones">
          <progress aria-label={t.afinar.van(van, plan?.mensajes ?? tope)} value={van} max={plan?.mensajes ?? tope} />
          <span role="status">{t.afinar.van(van, plan?.mensajes ?? tope)}</span>
          <Boton disabled={parando} onClick={() => (setParando(true), void puente.detenerAfinacion())}>
            {parando ? t.afinar.deteniendo : t.afinar.detener}
          </Boton>
        </div>
      ) : (
        <div className="equipo-botones">
          <Menu
            etiqueta={t.afinar.tope}
            valor={String(tope)}
            opciones={TOPES.map((n) => ({ id: String(n), nombre: t.afinar.mensajes(n), detalle: t.afinar.rinde[n] }))}
            alElegir={(n) => {
              setTope(Number(n));
              setPlan(null);
            }}
          />
          <Boton onClick={() => void ver()}>{t.afinar.ver}</Boton>
        </div>
      )}
      {plan && !corre && (
        <>
          {plan.mensajes === 0 ? (
            <p>{t.afinar.sinRivales}</p>
          ) : (
            <>
              <p>{t.afinar.plan(plan.combinaciones.length, plan.mensajes)}</p>
              {lista(plan.combinaciones, false)}
              <p>{visible(plan.aviso)}</p>
              <div className="equipo-botones">
                <Boton variante="principal" onClick={() => void mandar()}>
                  {t.afinar.mandar(plan.mensajes)}
                </Boton>
                <Boton onClick={() => setPlan(null)}>{textos.quien.cancelar}</Boton>
              </div>
            </>
          )}
        </>
      )}
      {salida && (
        <div role="status">
          <p>{salida.detenida ? t.afinar.detenida(salida.mensajes) : t.afinar.lista(salida.mensajes)}</p>
          {lista(salida.combinaciones, true)}
        </div>
      )}
      {!corre && (
        <div className="equipo-botones">
          <Boton onClick={() => void hacer(async () => (await puente.borrarAfinaciones(), setSalida(null), setBorradas(true), alAcabar()))}>{t.afinar.borrar}</Boton>
          {borradas && <span role="status">{t.afinar.borradas}</span>}
        </div>
      )}
      {error && <p role="alert">{error}</p>}
    </div>
  );
}
