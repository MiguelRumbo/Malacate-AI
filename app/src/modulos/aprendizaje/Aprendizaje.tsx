import { ArrowLeft, ChevronRight, Trash2 } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import type { Ajuste, Ia, Informe } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { FiguraIa } from "../../ui/FiguraAgente";
import { Interruptor } from "../../ui/Interruptor";
import { Mas } from "../../ui/Mas";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { motivo, type useAprendido } from "./useAprendido";
import "./aprendizaje.css";

const t = textos.aprendizaje;
const esfuerzos: Record<string, string> = textos.esfuerzos.nombres;
const IAS = Object.keys(textos.ias) as Ia[];

type NombreModelo = (ia: Ia, id: string | null) => string | null;

/** Qué hace un ajuste y por qué. */
function frase({ que, casos }: Ajuste, nombreModelo: NombreModelo): [string, string] {
  if (que.tipo === "Documenta") return [t.documenta(textos.ias[que.dato.ia]), t.porqueDocumenta];
  if (que.tipo === "Programa") return [t.programa(textos.ias[que.dato.ia]), t.porquePrograma(textos.ias[que.dato.cansada], casos)];
  const { ia, modelo, esfuerzo } = que.dato;
  const partes = [
    textos.ias[ia],
    modelo && visible(nombreModelo(ia, modelo) ?? modelo),
    esfuerzo && t.esfuerzo(esfuerzos[esfuerzo] ?? visible(esfuerzo)),
  ];
  return [t.prefiere(partes.filter(Boolean).join(", ")), t.porquePrefiere(casos)];
}

type Props = {
  puente: Puente;
  proyecto: { id: number; nombre: string };
  leido: ReturnType<typeof useAprendido>;
  nombreModelo: NombreModelo;
};

/** Una cosa a la vez, y después se vuelve a leer cómo quedó. */
function useHacer(releer: () => Promise<void>) {
  const [ocupado, setOcupado] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  async function hacer(tarea: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setFallo(null);
    try {
      await tarea();
    } catch (e) {
      // Ya resuelta: basta con enseñar cómo quedó.
      if ((e as { tipo?: string } | null)?.tipo !== "YaResuelto") setFallo(motivo(e));
    }
    await releer();
    setOcupado(false);
  }
  return { ocupado, fallo, setFallo, hacer };
}

/** Lo que Malacate quiere cambiar y solo cambia con un sí. */
function Pregunta({ ajuste: a, puente, leido, nombreModelo, pie, aviso }: Omit<Props, "proyecto"> & { ajuste: Ajuste; pie?: ReactNode; aviso?: string | null }) {
  const { ocupado, fallo, hacer } = useHacer(leido.releer);
  const ia = a.que.dato.ia;
  return (
    <Tarjeta
      className="aprendizaje-pregunta"
      aria-label={a.que.tipo === "Programa" ? t.pregunta(textos.ias[ia]) : frase(a, nombreModelo)[0]}
      pie={
        <>
          <Boton variante="principal" aria-disabled={ocupado} onClick={() => void hacer(() => puente.responderAjuste(a.id, true))}>
            {t.si}
          </Boton>
          <Boton aria-disabled={ocupado} onClick={() => void hacer(() => puente.responderAjuste(a.id, false))}>
            {t.no}
          </Boton>
          {pie}
        </>
      }
    >
      <div className="aprendizaje-dice">
        <FiguraIa ia={ia} lado={40} marca="teNecesita" />
        <div>
          <h2>{a.que.tipo === "Programa" ? t.pregunta(textos.ias[ia]) : frase(a, nombreModelo)[0]}</h2>
          <small>{a.que.tipo === "Programa" ? t.porqueProgramaSi(textos.ias[a.que.dato.cansada], a.casos) : frase(a, nombreModelo)[1]}</small>
        </div>
      </div>
      {(fallo ?? aviso) && <p role="alert">{fallo ?? aviso}</p>}
    </Tarjeta>
  );
}

/** En «Quién hace qué»: lo que pregunta, o en una línea lo que ya ajustó. */
export function LoAprendido({ alVerTodo, ...props }: Omit<Props, "proyecto"> & { alVerTodo: () => void }) {
  const { datos, error } = props.leido;
  const pregunta = datos?.ajustes.find((a) => a.situacion === "Pregunta");
  const ver = (
    <button type="button" className="enlace aprendizaje-ver" onClick={alVerTodo}>
      {t.corto} <ChevronRight size={16} aria-hidden="true" />
    </button>
  );
  if (pregunta) return <Pregunta key={pregunta.id} {...props} ajuste={pregunta} pie={ver} />;
  const ultimo = datos?.ajustes.find((a) => a.situacion === "Activo");
  return (
    <Tarjeta titulo={t.corto} pie={ver}>
      {error ? <p role="alert">{error}</p> : <p className="apoyo">{!datos ? t.cargando : datos.pausa ? t.enPausa : ultimo ? frase(ultimo, props.nombreModelo)[0] : t.sinAjustes}</p>}
    </Tarjeta>
  );
}

/** Todo lo aprendido del proyecto, con su porqué y cómo deshacerlo. Se usa con `key` del proyecto. */
export function Aprendizaje({ marco, alVolver, puente, proyecto, leido, nombreModelo }: Props & { marco: Marco; alVolver: () => void }) {
  const { datos, error, releer } = leido;
  const { ocupado, fallo, setFallo, hacer } = useHacer(releer);
  const [preguntando, setPreguntando] = useState(false);
  const [borrado, setBorrado] = useState(false);
  const aviso = fallo ?? error;
  const preguntas = datos?.ajustes.filter((a) => a.situacion === "Pregunta") ?? [];
  const ajustados = datos?.ajustes.filter((a) => a.situacion !== "Pregunta") ?? [];
  const activos = ajustados.filter((a) => a.situacion === "Activo").length;
  const caso = (ia: Ia, nombre: string, valor: number, de: number, dice: string) => (
    <li key={ia} className={`renglon aprendizaje-caso ia-${ia}`}>
      <span className="renglon-texto">
        <span>
          <span className="punto" aria-hidden="true" /> {nombre}
        </span>
      </span>
      <span className="barra" role="meter" aria-label={nombre} aria-valuemin={0} aria-valuemax={de} aria-valuenow={valor}>
        <span style={{ width: `${de ? (valor / de) * 100 : 0}%` }} />
      </span>
      <small>{dice}</small>
    </li>
  );

  return (
    <Pantalla
      {...marco}
      className="aprendizaje"
      dato={!datos ? t.cargando : datos.pausa ? t.pausado : activos ? t.ajustes(activos) : t.observo}
      detalle={datos?.pausa ? t.enPausa : t.detalle}
      acciones={
        <>
          <Mas grupos={[[{ id: "borrar", nombre: t.borrar, icono: Trash2, alElegir: () => (setBorrado(false), setPreguntando(true)) }]]} />
          <Boton onClick={alVolver}>
            <ArrowLeft size={16} aria-hidden="true" /> {textos.ajustes.volver}
          </Boton>
        </>
      }
    >
      {aviso && (
        <div role="alert" className="vidrio denso aviso-suelto">
          {t.fallo} {aviso}
          <Boton
            onClick={() => {
              setFallo(null);
              void releer();
            }}
          >
            {textos.fallo.reintentar}
          </Boton>
        </div>
      )}
      {borrado && (
        <p role="status" className="vidrio medio aviso-suelto">
          {t.borrado}
        </p>
      )}
      {preguntando && (
        <Tarjeta vidrio="denso" role="alertdialog" aria-label={t.borrarPregunta}>
          <div className="pregunta-seguro">
            <strong>{t.borrarPregunta}</strong>
            <p>{t.borrarQue(proyecto.nombre)}</p>
            <div>
              <Boton
                variante="grana"
                aria-disabled={ocupado}
                onClick={() =>
                  void hacer(async () => {
                    await puente.borrarAprendizaje(proyecto.id);
                    setPreguntando(false);
                    setBorrado(true);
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
        </Tarjeta>
      )}
      {datos && (
        <>
          {preguntas.map((a) => (
            <Pregunta key={a.id} ajuste={a} puente={puente} leido={leido} nombreModelo={nombreModelo} />
          ))}
          <div className="lado-a-lado">
            <Tarjeta vidrio="denso" titulo={t.ajustados} pie={<small>{t.local}</small>}>
              <Renglon nombre={t.continuo} detalle={t.limites}>
                <Interruptor etiqueta={t.continuo} encendido={!datos.pausa} alCambiar={() => void hacer(() => puente.pausarAprendizaje(proyecto.id, !datos.pausa))} />
              </Renglon>
              {!ajustados.length && <p className="apoyo">{t.sinAjustes}</p>}
              <ul className="lista">
                {ajustados.map((a) => {
                  const [que, porque] = frase(a, nombreModelo);
                  return (
                    <li key={a.id}>
                      <Renglon nombre={que} detalle={[porque, a.situacion === "Apagado" && t.apagado, `${t.desde(new Date(a.desde).toLocaleDateString("es-MX", { day: "numeric", month: "short" }))}.`].filter(Boolean).join(" ")}>
                        <Boton aria-label={t.deshacerDe(que)} aria-disabled={ocupado} onClick={() => void hacer(() => puente.deshacerAjuste(a.id))}>
                          {t.deshacer}
                        </Boton>
                      </Renglon>
                    </li>
                  );
                })}
              </ul>
            </Tarjeta>
            <div className="aprendizaje-lado">
              {datos.a_ciegas.length > 0 && (
                <Tarjeta titulo={t.aCiegas} nota={t.aCiegasDetalle}>
                  <ul className="lista">{datos.a_ciegas.map(({ ia, elegida, de }) => caso(ia, textos.ias[ia], elegida, de, t.veces(elegida, de)))}</ul>
                </Tarjeta>
              )}
              <Tarjeta titulo={t.porSaber} nota={t.porSaberDetalle}>
                {!datos.por_saber.length && <p className="apoyo">{t.sinCasos}</p>}
                <ul className="lista">
                  {datos.por_saber.map(({ ia, modelo, casos }) =>
                    caso(ia, modelo ? `${textos.ias[ia]}, ${visible(nombreModelo(ia, modelo) ?? modelo)}` : textos.ias[ia], Math.min(casos, datos.hacen_falta), datos.hacen_falta, t.casos(casos, datos.hacen_falta)),
                  )}
                </ul>
              </Tarjeta>
              <Como puente={puente} proyecto={proyecto} datos={datos} />
            </div>
          </div>
        </>
      )}
    </Pantalla>
  );
}

/** Turnos por IA de los últimos 14 días, de lo que mide `consumo`. */
function Como({ puente, proyecto, datos }: { puente: Puente; proyecto: Props["proyecto"]; datos: unknown }) {
  const [informe, setInforme] = useState<Informe | "fallo" | null>(null);

  // `datos` cambia cuando hay algo nuevo que contar.
  useEffect(() => {
    let vivo = true;
    const hoy = new Date();
    const desde = new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() - 13).getTime();
    puente.consumo({ proyecto: proyecto.id, hilo: null, desde, hasta: null }, "Ia").then(
      (i) => vivo && setInforme(i),
      () => vivo && setInforme("fallo"),
    );
    return () => void (vivo = false);
  }, [puente, proyecto.id, datos]);

  const filas =
    informe && informe !== "fallo"
      ? IAS.flatMap((ia) => informe.filas.filter((f) => f.clave === ia && f.suma.turnos > 0).map((f) => ({ ia, turnos: f.suma.turnos })))
      : [];

  return (
    <Tarjeta titulo={t.como} nota={t.ultimos(proyecto.nombre)}>
      {informe === "fallo" && <p className="apoyo">{textos.motores.noDisponible}</p>}
      {informe && informe !== "fallo" && !filas.length && <p className="apoyo">{t.sinTurnos}</p>}
      {filas.length > 0 && (
        <>
          <div className="aprendizaje-reparto" aria-hidden="true">
            {filas.map((f) => (
              <span key={f.ia} className={`ia-${f.ia}`} style={{ flexGrow: f.turnos }} />
            ))}
          </div>
          <ul className="lista">
            {filas.map((f) => (
              <li key={f.ia} className={`aprendizaje-ia ia-${f.ia}`}>
                <span>
                  <span className="punto" aria-hidden="true" /> {textos.ias[f.ia]}
                </span>
                <small>{t.turnos(f.turnos)}</small>
              </li>
            ))}
          </ul>
        </>
      )}
    </Tarjeta>
  );
}
