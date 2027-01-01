import { ArrowLeft, ChevronDown, ChevronRight } from "lucide-react";
import { useEffect, useState } from "react";
import type { Afinado, BalancePorNivel, Eleccion, EstadoDelBalanceador, Ia, PlanDeAfinar, Proyecto, Tarea } from "../../contratos";
import type { Puente } from "../../puente";
import { explicarBalance as explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";
import { Tarjeta } from "../../ui/Tarjeta";
import { Respuesta } from "./Respuesta";

const t = textos.balance;
const TAREAS = Object.keys(textos.tareas) as Tarea[];
const TOPES = [16, 32, 64, 128];

type Props = { puente: Puente; proyecto: Proyecto; nombreModelo: (ia: Ia, id: string | null) => string | null };

const esfuerzo = (id: string | null) => id && ((textos.esfuerzos.nombres as Record<string, string>)[id] ?? visible(id)).toLowerCase();
const dia = (fecha: string) => new Date(`${fecha}T12:00:00`).toLocaleDateString("es-MX", { day: "numeric", month: "short", year: "numeric" });

/** Qué IA, modelo y esfuerzo tocan según el trabajo, y de dónde sale. Se usa con `key` del proyecto. */
export function Balance({ puente, proyecto, nombreModelo }: Props) {
  const { balance } = proyecto.reglas;
  const [tarea, setTarea] = useState<Tarea>("Implementar");
  const [tabla, setTabla] = useState<{ tarea: Tarea; niveles: BalancePorNivel[] } | null>(null);
  // Vale solo para las reglas con que se preguntó.
  const [toca, setToca] = useState<{ tarea: Tarea; reglas: Proyecto["reglas"]; eleccion: Eleccion } | null>(null);
  const [estado, setEstado] = useState<EstadoDelBalanceador | null>(null);
  const [vuelta, setVuelta] = useState(0);
  const [abierto, setAbierto] = useState<string | null>(null);
  const [origen, setOrigen] = useState(false);
  const [dicho, setDicho] = useState<string | null>(null);
  const [buscando, setBuscando] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    const fallo = (e: unknown) => vivo && setError(explicar(e));
    puente.ensayarReparto(proyecto.id, tarea).then((eleccion) => vivo && setToca({ tarea, reglas: proyecto.reglas, eleccion }), fallo);
    if (balance.encendido) {
      puente.balance(proyecto.id, tarea).then((niveles) => vivo && setTabla({ tarea, niveles }), fallo);
      puente.estadoDelBalanceador().then((e) => vivo && setEstado(e), () => {});
    }
    return () => void (vivo = false);
  }, [puente, proyecto, balance, tarea, vuelta]);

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

  const fallo = error && <p role="alert">{error}</p>;
  if (origen)
    return (
      <Tarjeta
        vidrio="denso"
        titulo={t.deDonde}
        nota={estado ? t.datos(estado.modelos, dia(estado.fecha)) : undefined}
        aparte={
          <Boton onClick={() => setOrigen(false)}>
            <ArrowLeft size={16} aria-hidden="true" /> {textos.ajustes.volver}
          </Boton>
        }
      >
        <div className="formulario recorre">
          {fallo}
          <p className="apoyo">{t.comoSeLee}</p>
          <div className="campo-acciones">
            <Boton disabled={buscando} onClick={() => void buscar()}>
              {buscando ? t.buscando : t.buscar}
            </Boton>
            {dicho && <span role="status">{dicho}</span>}
          </div>
          <Afinar puente={puente} proyecto={proyecto} alAcabar={() => setVuelta((v) => v + 1)} />
          <h3>{t.pruebas}</h3>
          <ul className="lista">
            {estado?.pruebas.map((p) => (
              <li key={p.id} className="balance-prueba">
                <span>
                  {visible(p.nombre)}, {dia(p.fecha)}
                </span>
                <small>
                  {visible(p.mide)}. {visible(p.autor)}. {visible(p.fuente)}
                </small>
              </li>
            ))}
          </ul>
          <small>{t.huecos}</small>
        </div>
      </Tarjeta>
    );

  const niveles = tabla?.tarea === tarea ? tabla.niveles : null;
  const hoy = toca?.tarea === tarea && toca.reglas === proyecto.reglas ? toca.eleccion : null;
  // Con el balanceador, lo que toca ya se ve en la tabla; una regla de la persona manda sobre ella.
  const suya = proyecto.reglas.reparto.find((r) => r.encendida && r.origen !== "Fabrica" && r.tareas.includes(tarea));
  const notas = niveles?.flatMap((n) => n.opciones.map((o) => o.nota)) ?? [];
  const mejor = Math.max(...notas, 0);
  const peor = Math.min(...notas, mejor);
  return (
    <Tarjeta
      vidrio="denso"
      titulo={textos.tareas[tarea]}
      aparte={<Menu etiqueta={t.para} rotulo={t.otroTrabajo} valor={tarea} opciones={TAREAS.map((id) => ({ id, nombre: textos.tareas[id] }))} alElegir={(id) => (setTarea(id as Tarea), setAbierto(null))} />}
      pie={
        balance.encendido && (
          <button type="button" className="enlace" onClick={() => setOrigen(true)}>
            {t.deDonde} <ChevronRight size={16} aria-hidden="true" />
          </button>
        )
      }
    >
      {fallo}
      {(!balance.encendido || suya) && hoy && (
        <div className="casilla balance-toca" role="status">
          <Respuesta eleccion={hoy} nombreModelo={nombreModelo} />
        </div>
      )}
      {balance.encendido && (
        <>
          {!niveles && !error && (
            <p role="status" className="apoyo">
              {t.leyendo}
            </p>
          )}
          {niveles?.every((n) => !n.opciones.length) && <p className="apoyo">{t.nadie}</p>}
          <ul className="lista recorre" aria-label={t.quien}>
            {niveles?.map(({ nivel, opciones: [una, ...otras] }) => {
              if (!una) return null;
              const abre = abierto === nivel;
              const Flecha = abre ? ChevronDown : ChevronRight;
              return (
                <li key={nivel} className={`ia-${una.ia}`}>
                  <button type="button" className="renglon balance-nivel" aria-expanded={abre} onClick={() => setAbierto(abre ? null : nivel)}>
                    <span className="renglon-texto">
                      <span>{t.niveles[nivel].nombre}</span>
                      <small>{t.niveles[nivel].detalle}</small>
                    </span>
                    <span className="renglon-texto">
                      <span>
                        <span className="punto" aria-hidden="true" /> <strong>{textos.ias[una.ia]}</strong>
                      </span>
                      <small>{[visible(una.nombre), esfuerzo(una.esfuerzo)].filter(Boolean).join(", ")}</small>
                    </span>
                    <span className="barra" role="meter" aria-label={t.puntos(una.nota)} aria-valuemin={0} aria-valuemax={Math.round(mejor)} aria-valuenow={Math.round(una.nota)}>
                      {/* Los puntos van muy juntos: se compara contra el más bajo que se ofrece, no contra cero. */}
                      <span style={{ width: `${mejor > peor ? 30 + ((una.nota - peor) / (mejor - peor)) * 70 : 100}%` }} />
                    </span>
                    <Flecha size={16} aria-hidden="true" />
                  </button>
                  {abre && (
                    <div className="casilla balance-detalle">
                      <small>
                        {[
                          t.nota(una.nota, una.duda),
                          t.sustento[una.sustento],
                          una.gasto !== null && t.gasto(una.gasto),
                          una.casos > 0 && t.contigo(una.bien, una.casos, una.aprendido),
                          !una.alcanza && t.noLlega,
                        ]
                          .filter(Boolean)
                          .join(", ")}
                      </small>
                      {otras.length > 0 && (
                        <>
                          <h3>{t.otras}</h3>
                          <ol className="balance-probadas">
                            {otras.map((o) => (
                              <li key={`${o.ia} ${o.modelo} ${o.esfuerzo}`}>
                                {[textos.ias[o.ia], visible(o.nombre), esfuerzo(o.esfuerzo)].filter(Boolean).join(", ")} <small>{[t.nota(o.nota, o.duda), o.gasto !== null && t.gasto(o.gasto)].filter(Boolean).join(", ")}</small>
                              </li>
                            ))}
                          </ol>
                        </>
                      )}
                    </div>
                  )}
                </li>
              );
            })}
          </ul>
        </>
      )}
    </Tarjeta>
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
    <div className="formulario" role="group" aria-label={t.afinar.titulo}>
      <h3>{t.afinar.titulo}</h3>
      <small>{t.afinar.detalle}</small>
      {corre ? (
        <div className="campo-acciones">
          <progress aria-label={t.afinar.van(van, plan?.mensajes ?? tope)} value={van} max={plan?.mensajes ?? tope} />
          <span role="status">{t.afinar.van(van, plan?.mensajes ?? tope)}</span>
          <Boton disabled={parando} onClick={() => (setParando(true), void puente.detenerAfinacion())}>
            {parando ? t.afinar.deteniendo : t.afinar.detener}
          </Boton>
        </div>
      ) : (
        <div className="campo-acciones">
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
              <div className="campo-acciones">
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
        <div className="campo-acciones">
          <Boton onClick={() => void hacer(async () => (await puente.borrarAfinaciones(), setSalida(null), setBorradas(true), alAcabar()))}>{t.afinar.borrar}</Boton>
          {borradas && <span role="status">{t.afinar.borradas}</span>}
        </div>
      )}
      {error && <p role="alert">{error}</p>}
    </div>
  );
}
