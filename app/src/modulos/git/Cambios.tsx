import { ChevronRight, FileText, ListOrdered, WrapText } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import type { Cambio, Cambios as Lista, Detalle, Envio, Linea, Nota, Periodo, Recorrida } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Codigo, numeroDe, useAjuste } from "../../ui/Codigo";
import { Cuenta } from "../../ui/Cuenta";
import { Menu } from "../../ui/Menu";
import { Comparadas, useCapturas } from "../../ui/Recorrido";
import { Tarjeta } from "../../ui/Tarjeta";
import { ArchivosHilo } from "./ArchivosHilo";
import { Notas } from "./Notas";
import "./cambios.css";

const t = textos.cambios;
const r = textos.recorrido;
const POR_PAGINA = 200;

type Props = {
  puente: Puente;
  hilo: number;
  /** El chat del proyecto no tiene de dónde nació. */
  principal: boolean;
  periodo: Periodo;
  alPeriodo: (periodo: Periodo) => void;
  /** `null` mientras se lee. */
  cambios: Lista | null;
  error: string | null;
  /** Con qué IA y modo salen las notas. `null`: ninguna sirve ahora. */
  envio: Omit<Envio, "texto"> | null;
  /** Otra lectura de `cambios` cambia esto: el archivo abierto se vuelve a leer. */
  version: number;
  /** Una IA trabaja en él. */
  ocupado: boolean;
};

/** Qué se ve a la izquierda: los pasos contados, los archivos que cambiaron o la copia entera. */
type Modo = "pasos" | "archivos" | "copia";

/** Lo que cambió, a la izquierda; cómo cambió, a la derecha. Se usa con `key` del hilo. */
export function Cambios({ puente, hilo, principal, periodo, alPeriodo, cambios, error, envio, version, ocupado }: Props) {
  const [pedido, setPedido] = useState<Modo | null>(null);
  const [paso, setPaso] = useState(0);
  const [abierto, setAbierto] = useState<string | null>(null);
  const { ajustar, cambiar } = useAjuste();
  const [fallo, setFallo] = useState<string | null>(null);
  const [notas, setNotas] = useState<Nota[]>([]);
  const [cuantos, setCuantos] = useState(POR_PAGINA);
  const [hecho, setHecho] = useState<Recorrida | null>(null);
  const [pidiendo, setPidiendo] = useState(false);
  const capturas = useCapturas(puente.capturas, hilo, version);

  const archivos = cambios?.archivos ?? [];
  const pasos = hecho?.recorrido.pasos ?? [];
  const modo = pedido ?? (pasos.length && periodo !== "SinGuardar" ? "pasos" : "archivos");
  const ruta = abierto !== null && archivos.some((a) => a.ruta === abierto) ? abierto : (archivos[0]?.ruta ?? null);

  const leerNotas = useCallback(() => puente.notas(hilo).then(setNotas), [puente, hilo]);
  useEffect(() => void leerNotas().catch((e) => setFallo(explicar(e))), [leerNotas]);
  useEffect(() => void puente.recorrido(hilo).then(setHecho, () => {}), [puente, hilo, version, ocupado]);

  async function contar() {
    setPidiendo(true);
    setFallo(null);
    try {
      await puente.pedirRecorrido(hilo);
    } catch (e) {
      setFallo(explicar(e));
    }
    setPidiendo(false);
  }

  const verArchivo = (suya: Cambio) => <Archivo key={`${periodo} ${suya.ruta}`} puente={puente} hilo={hilo} periodo={periodo} cambio={suya} version={version} ajustar={ajustar} envio={envio} alAnotar={leerNotas} />;
  const ajuste = (
    <Boton className="boton-icono boton-liso" aria-pressed={ajustar} aria-label={t.ajustar} title={t.ajustarDetalle} onClick={cambiar}>
      <WrapText size={16} aria-hidden="true" />
    </Boton>
  );
  const titulo = (suya: Cambio) => (
    <header className="cambios-cual">
      <FileText size={16} aria-hidden="true" />
      <h2>
        <code title={visible(suya.ruta)}>{visible(suya.ruta)}</code>
      </h2>
      {suya.clase !== "Cambiado" && <small>{t.clases[suya.clase]}</small>}
      <Cuenta {...suya} />
      {ajuste}
    </header>
  );

  if (modo === "copia") return <ArchivosHilo puente={puente} hilo={hilo} cambios={archivos} version={version} alVolver={() => setPedido(null)} />;

  const opciones = (principal ? (["UltimoTurno", "SinGuardar"] as const) : (["TodoElHilo", "UltimoTurno", "SinGuardar"] as const)).map((id) => ({ id, nombre: t.periodos[id] }));
  const elPaso = pasos[Math.min(paso, pasos.length - 1)];
  const suyos = elPaso ? elPaso.archivos.map((d) => archivos.find((a) => a.ruta === d.ruta)).filter((a): a is Cambio => !!a) : [];
  const abiertoAhora = archivos.find((a) => a.ruta === ruta);
  return (
    <div className="lado-a-lado siempre cambios">
      <Tarjeta
        titulo={modo === "pasos" ? r.cuantos(pasos.length) : cambios ? t.cuantos(cambios.total) : t.leyendo}
        aparte={<Menu etiqueta={t.desde} valor={periodo} opciones={opciones} alElegir={(id) => alPeriodo(id as Periodo)} />}
        pie={
          <>
            {modo === "pasos" ? (
              <button type="button" className="enlace" onClick={() => setPedido("archivos")}>
                {t.verTodos} <ChevronRight size={16} aria-hidden="true" />
              </button>
            ) : (
              <>
                {pasos.length > 0 ? (
                  <button type="button" className="enlace" onClick={() => setPedido("pasos")}>
                    <ListOrdered size={16} aria-hidden="true" /> {r.ver}
                  </button>
                ) : (
                  archivos.length > 0 && (
                    <Boton disabled={ocupado || pidiendo} title={r.gasta} onClick={() => void contar()}>
                      {r.pedir}
                    </Boton>
                  )
                )}
                <button type="button" className="enlace" onClick={() => setPedido("copia")}>
                  {t.verCopia} <ChevronRight size={16} aria-hidden="true" />
                </button>
              </>
            )}
          </>
        }
      >
        <div className="recorre cambios-indice">
          {error && <p role="alert">{error}</p>}
          {cambios && !archivos.length && <p className="apoyo">{t.vacio}</p>}
          {modo === "pasos" ? (
            <>
              {hecho?.viejo && (
                <p className="apoyo cambios-viejo">
                  {r.viejo}{" "}
                  <button type="button" className="enlace" disabled={ocupado || pidiendo} title={r.gasta} onClick={() => void contar()}>
                    {r.otraVez}
                  </button>
                </p>
              )}
              <ol className="cambios-pasos">
                {pasos.map((p, i) => (
                  <li key={i}>
                    <button type="button" aria-current={p === elPaso ? "true" : undefined} onClick={() => setPaso(i)}>
                      <span aria-hidden="true">{i + 1}</span>
                      {visible(p.titulo)}
                    </button>
                  </li>
                ))}
              </ol>
              {(["probar", "cuidado"] as const).map(
                (cual) =>
                  !!hecho?.recorrido[cual].length && (
                    <section key={cual}>
                      <h3>{r[cual]}</h3>
                      <ul>
                        {hecho.recorrido[cual].map((l, i) => (
                          <li key={i}>{visible(l)}</li>
                        ))}
                      </ul>
                    </section>
                  ),
              )}
            </>
          ) : (
            <>
              <ul className="cambios-lista" aria-label={t.archivos}>
                {archivos.slice(0, cuantos).map((a) => (
                  <li key={a.ruta}>
                    <button type="button" aria-current={a.ruta === ruta ? "true" : undefined} onClick={() => setAbierto(a.ruta)}>
                      <code title={visible(a.ruta)}>{visible(a.ruta)}</code>
                      {a.clase !== "Cambiado" && <small>{t.clases[a.clase]}</small>}
                      <Cuenta {...a} />
                    </button>
                  </li>
                ))}
              </ul>
              {archivos.length > cuantos && <Boton onClick={() => setCuantos(cuantos + POR_PAGINA)}>{t.verMas}</Boton>}
              {cambios && cambios.total > archivos.length && <p className="apoyo">{t.primeros(archivos.length, cambios.total)}</p>}
            </>
          )}
          {fallo && <p role="alert">{fallo}</p>}
          <Notas puente={puente} hilo={hilo} notas={notas} releer={leerNotas} envio={envio} />
        </div>
      </Tarjeta>
      <Tarjeta vidrio="denso" className="cambios-hoja">
        {modo === "pasos" && elPaso ? (
          <div className="recorre" tabIndex={0} key={paso}>
            <div className="cambios-porque">
              <h2>{visible(elPaso.titulo)}</h2>
              <p>{visible(elPaso.porque)}</p>
              {elPaso.captura && <Comparadas leer={puente.imagen} nombre={elPaso.captura} capturas={capturas} />}
            </div>
            {suyos.map((a) => (
              <section key={a.ruta} aria-label={visible(a.ruta)}>
                {titulo(a)}
                {verArchivo(a)}
              </section>
            ))}
            {elPaso.archivos.length > suyos.length && <p className="apoyo cambios-porque">{t.otroPeriodo}</p>}
          </div>
        ) : (
          abiertoAhora && (
            <>
              {titulo(abiertoAhora)}
              <div className="recorre" tabIndex={0} key={ruta}>
                {verArchivo(abiertoAhora)}
              </div>
            </>
          )
        )}
      </Tarjeta>
    </div>
  );
}

type DeArchivo = Pick<Props, "puente" | "hilo" | "periodo" | "version" | "envio"> & { cambio: Cambio; ajustar: boolean; alAnotar: () => Promise<void> };

/** Las líneas de uno. Al pulsar un número se comenta esa línea. */
function Archivo({ puente, hilo, periodo, version, envio, cambio: { ruta, antes }, ajustar, alAnotar }: DeArchivo) {
  const [detalle, setDetalle] = useState<Detalle | null>(null);
  const [fallo, setFallo] = useState<string | null>(null);
  const [linea, setLinea] = useState<Linea | null>(null);

  // Al volver a leerlo, lo anterior sigue a la vista hasta que llega lo nuevo.
  useEffect(() => {
    let vivo = true;
    puente.detalle(hilo, periodo, ruta, antes).then(
      (datos) => {
        if (!vivo) return;
        setDetalle(datos);
        setFallo(null);
      },
      (e) => vivo && setFallo(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente, hilo, periodo, ruta, antes, version]);

  return (
    <div className="cambios-archivo">
      {antes && <p>{t.antes(visible(antes))}</p>}
      {fallo ? <p role="alert">{fallo}</p> : !detalle && <p>{t.leyendo}</p>}
      {detalle && (
        <Codigo detalle={detalle} ajustar={ajustar} alSenalar={setLinea} senalada={linea && { clase: linea.clase, numero: numeroDe(linea) }}>
          {linea && (
            <Comentario
              key={`${linea.clase} ${numeroDe(linea)}`}
              linea={linea}
              puedeEnviar={!!envio}
              alCerrar={() => setLinea(null)}
              alGuardar={async (texto, yEnviar) => {
                await puente.anotar(hilo, { tipo: "Linea", dato: { ruta, clase: linea.clase, numero: numeroDe(linea), codigo: linea.texto } }, texto);
                if (yEnviar && envio) await puente.enviarNotas(hilo, { ...envio, texto: "" });
                await alAnotar();
              }}
            />
          )}
        </Codigo>
      )}
    </div>
  );
}

function Comentario({ linea, puedeEnviar, alCerrar, alGuardar }: { linea: Linea; puedeEnviar: boolean; alCerrar: () => void; alGuardar: (texto: string, yEnviar: boolean) => Promise<void> }) {
  const [texto, setTexto] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const titulo = (linea.clase === "Menos" ? t.tuComentarioQuitada : t.tuComentario)(numeroDe(linea));

  async function guardar(yEnviar: boolean) {
    if (ocupado || !texto.trim()) return;
    setOcupado(true);
    setError(null);
    try {
      await alGuardar(texto, yEnviar);
      alCerrar();
    } catch (e) {
      setError(explicar(e));
      setOcupado(false);
    }
  }

  return (
    <div className="comentario encima">
      <div>
        <strong>{titulo}</strong>
        <small>{t.noGithub}</small>
      </div>
      <textarea className="entrada" aria-label={titulo} placeholder={t.marcador} rows={3} autoFocus value={texto} onChange={(e) => setTexto(e.target.value)} />
      {error && <p role="alert">{error}</p>}
      <div className="comentario-botones">
        <Boton onClick={alCerrar}>{t.descartar}</Boton>
        <Boton disabled={ocupado || !texto.trim()} onClick={() => void guardar(false)}>
          {t.guardar}
        </Boton>
        <Boton variante="principal" disabled={ocupado || !texto.trim() || !puedeEnviar} onClick={() => void guardar(true)}>
          {t.enviar}
        </Boton>
      </div>
    </div>
  );
}
