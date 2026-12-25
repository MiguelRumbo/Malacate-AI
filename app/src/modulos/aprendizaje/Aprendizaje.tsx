import { Lock, MessageCircleQuestion, Sparkles } from "lucide-react";
import { useEffect, useState } from "react";
import type { Ajuste, Ia, Informe } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { BloqueGrana, visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { motivo, type useAprendido } from "./useAprendido";
import "./aprendizaje.css";

const t = textos.aprendizaje;
const esfuerzos: Record<string, string> = textos.esfuerzos.nombres;
const IAS = Object.keys(textos.ias) as Ia[];
const ICONOS = [Sparkles, MessageCircleQuestion, Lock];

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

/** Se usa con `key` del proyecto. */
export function Aprendizaje({ puente, proyecto, leido: { datos, error, releer }, nombreModelo }: Props) {
  const [ocupado, setOcupado] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  const [preguntando, setPreguntando] = useState(false);
  const [borrado, setBorrado] = useState(false);

  async function hacer(tarea: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setFallo(null);
    setBorrado(false);
    try {
      await tarea();
    } catch (e) {
      // Ya resuelta: basta con enseñar cómo quedó.
      if ((e as { tipo?: string } | null)?.tipo !== "YaResuelto") setFallo(motivo(e));
    }
    await releer();
    setOcupado(false);
  }

  const aviso = fallo ?? error;
  const preguntas = datos?.ajustes.filter((a) => a.situacion === "Pregunta") ?? [];
  const ajustados = datos?.ajustes.filter((a) => a.situacion !== "Pregunta") ?? [];

  return (
    <div className="aprendizaje">
      <div className="aprendizaje-principal">
        <header>
          <div>
            <h1>{t.titulo}</h1>
            <p>{t.detalle}</p>
          </div>
          {datos && (
            <div className="aprendizaje-fila">
              <span aria-hidden="true">{t.continuo}</span>
              <Interruptor
                etiqueta={t.continuo}
                encendido={!datos.pausa}
                alCambiar={() => void hacer(() => puente.pausarAprendizaje(proyecto.id, !datos.pausa))}
              />
            </div>
          )}
        </header>
        {aviso && (
          <div role="alert" className="aprendizaje-fila aprendizaje-fallo">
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
        {!datos && !error && <p>{t.cargando}</p>}
        {datos && (
          <>
            {datos.pausa && <p role="status">{t.enPausa}</p>}
            {preguntas.map((a) => (
              <BloqueGrana
                key={a.id}
                titulo={a.que.tipo === "Programa" ? t.pregunta(textos.ias[a.que.dato.ia]) : frase(a, nombreModelo)[0]}
                acciones={
                  <>
                    <Boton variante="grana" aria-disabled={ocupado} onClick={() => void hacer(() => puente.responderAjuste(a.id, true))}>
                      {t.si}
                    </Boton>
                    <Boton aria-disabled={ocupado} onClick={() => void hacer(() => puente.responderAjuste(a.id, false))}>
                      {t.no}
                    </Boton>
                  </>
                }
              >
                {a.que.tipo === "Programa" ? t.porqueProgramaSi(textos.ias[a.que.dato.cansada], a.casos) : frase(a, nombreModelo)[1]}
              </BloqueGrana>
            ))}
            <section aria-labelledby="aprendizaje-ajustados">
              <h2 id="aprendizaje-ajustados">{t.ajustados}</h2>
              {!ajustados.length && <p>{t.sinAjustes}</p>}
              <ul>
                {ajustados.map((a) => {
                  const [que, porque] = frase(a, nombreModelo);
                  return (
                    <li key={a.id}>
                      <div>
                        <strong>{que}</strong>
                        <p>{porque}</p>
                        {a.situacion === "Apagado" && <p>{t.apagado}</p>}
                      </div>
                      <small>{t.desde(new Date(a.desde).toLocaleDateString("es-MX", { day: "numeric", month: "short" }))}</small>
                      <Boton aria-label={t.deshacerDe(que)} aria-disabled={ocupado} onClick={() => void hacer(() => puente.deshacerAjuste(a.id))}>
                        {t.deshacer}
                      </Boton>
                    </li>
                  );
                })}
              </ul>
            </section>
            {datos.a_ciegas.length > 0 && (
              <section aria-labelledby="aprendizaje-a-ciegas">
                <h2 id="aprendizaje-a-ciegas">{t.aCiegas}</h2>
                <p>{t.aCiegasDetalle}</p>
                {datos.a_ciegas.map(({ ia, elegida, de }) => (
                  <div key={ia} className={`aprendizaje-caso ia-${ia}`}>
                    <span>
                      <span className="punto" aria-hidden="true" /> {textos.ias[ia]}
                    </span>
                    <progress aria-label={textos.ias[ia]} value={elegida} max={de} />
                    <small>{t.veces(elegida, de)}</small>
                  </div>
                ))}
              </section>
            )}
            <section aria-labelledby="aprendizaje-por-saber">
              <h2 id="aprendizaje-por-saber">{t.porSaber}</h2>
              <p>{t.porSaberDetalle}</p>
              {!datos.por_saber.length && <p>{t.sinCasos}</p>}
              {datos.por_saber.map(({ ia, modelo, casos }) => {
                const nombre = modelo ? `${textos.ias[ia]}, ${visible(nombreModelo(ia, modelo) ?? modelo)}` : textos.ias[ia];
                return (
                  <div key={ia} className={`aprendizaje-caso ia-${ia}`}>
                    <span>
                      <span className="punto" aria-hidden="true" /> {nombre}
                    </span>
                    <progress aria-label={nombre} value={Math.min(casos, datos.hacen_falta)} max={datos.hacen_falta} />
                    <small>{t.casos(casos, datos.hacen_falta)}</small>
                  </div>
                );
              })}
            </section>
          </>
        )}
      </div>

      <aside>
        <Como puente={puente} proyecto={proyecto} datos={datos} />
        <section aria-labelledby="aprendizaje-hasta">
          <h2 id="aprendizaje-hasta">{t.hasta}</h2>
          {t.limites.map(([titulo, detalle], i) => {
            const Icono = ICONOS[i]!;
            return (
              <div key={titulo} className="aprendizaje-limite">
                <Icono size={16} aria-hidden="true" />
                <div>
                  <h3>{titulo}</h3>
                  <p>{detalle}</p>
                </div>
              </div>
            );
          })}
        </section>
        <footer>
          <p>{t.local}</p>
          <details>
            <summary>{t.ver}</summary>
            <p>{t.verDetalle}</p>
          </details>
          <Boton onClick={() => setPreguntando(true)}>{t.borrar}</Boton>
          {preguntando && (
            <div role="alertdialog" aria-label={t.borrarPregunta} className="aprendizaje-seguro">
              <strong>{t.borrarPregunta}</strong>
              <p>{t.borrarQue(proyecto.nombre)}</p>
              <div className="aprendizaje-fila">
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
          )}
          {borrado && <p role="status">{t.borrado}</p>}
        </footer>
      </aside>
    </div>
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
    <section aria-labelledby="aprendizaje-como">
      <h2 id="aprendizaje-como">{t.como}</h2>
      <p>{t.ultimos(proyecto.nombre)}</p>
      {informe === "fallo" && <p>{textos.motores.noDisponible}</p>}
      {informe && informe !== "fallo" && !filas.length && <p>{t.sinTurnos}</p>}
      {filas.length > 0 && (
        <>
          <div className="aprendizaje-reparto" aria-hidden="true">
            {filas.map((f) => (
              <span key={f.ia} className={`ia-${f.ia}`} style={{ flexGrow: f.turnos }} />
            ))}
          </div>
          {filas.map((f) => (
            <div key={f.ia} className={`aprendizaje-ia ia-${f.ia}`}>
              <span>
                <span className="punto" aria-hidden="true" /> {textos.ias[f.ia]}
              </span>
              <span>{t.turnos(f.turnos)}</span>
            </div>
          ))}
        </>
      )}
    </section>
  );
}
