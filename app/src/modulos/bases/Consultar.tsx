import { Play, RefreshCw, Square, Table2 } from "lucide-react";
import { useCallback, useEffect, useState, type ReactNode } from "react";
import type { Conexion, Filas, Tabla } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { visible } from "../../ui/BloqueGrana";
import { Pantalla } from "../../ui/Pantalla";
import { Tarjeta } from "../../ui/Tarjeta";
import "../../ui/Campo.css";
import { explicarBases, tipoDe } from "./explicar";
import { claseDe, mirar } from "./palabras";

const t = textos.bases;

type Props = {
  puente: Puente;
  conexion: Conexion;
  marco: { sobre: string; dato: string; detalle: ReactNode };
  acciones: ReactNode;
  avisos: ReactNode;
  /** Las demás conexiones. */
  otras: ReactNode;
  /** Qué puede hacer una IA con ella. */
  prestar: ReactNode;
  /** Lo que falló fuera de la consulta. */
  fallo: string | null;
  alCerrarse: () => Promise<void>;
};

/** Una conexión abierta: sus tablas, la consulta y lo que contestó. Se usa con `key` de la conexión. */
export function Consultar({ puente, conexion, marco, acciones, avisos, otras, prestar, fallo: falloDeFuera, alCerrarse }: Props) {
  const { id, ficha } = conexion;
  const clase = claseDe(ficha.donde);
  const [tablas, setTablas] = useState<Tabla[] | null>(null);
  const [texto, setTexto] = useState("");
  const [corriendo, setCorriendo] = useState(false);
  // Lo que espera un sí, tal como se va a ejecutar.
  const [porConfirmar, setPorConfirmar] = useState<string | null>(null);
  const [filas, setFilas] = useState<Filas | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [mirada, setMirada] = useState<string | null>(null);

  const fallo = useCallback(
    (e: unknown) => {
      setError(explicarBases(e));
      if (tipoDe(e) === "Cerrada" || tipoDe(e) === "Apagada") void alCerrarse();
    },
    [alCerrarse],
  );
  const leerTablas = useCallback(() => puente.basesEstructura(id).then(setTablas, fallo), [puente, id, fallo]);
  useEffect(() => void leerTablas(), [leerTablas]);

  async function ejecutar(que: string, confirmada = false) {
    if (corriendo || que.trim() === "") return;
    setCorriendo(true);
    setPorConfirmar(null);
    setError(null);
    setFilas(null);
    try {
      setFilas(await puente.basesConsultar(id, que, confirmada));
      if (confirmada) void leerTablas();
    } catch (e) {
      if (tipoDe(e) === "PideConfirmar") setPorConfirmar(que);
      else fallo(e);
    }
    setCorriendo(false);
  }

  const claveDe = (x: Tabla) => `${x.esquema}.${x.nombre}`;

  async function abrirTabla(tabla: Tabla) {
    if (tabla.columnas.length > 0) return;
    await puente.basesColumnas(id, tabla.nombre).then((columnas) => setTablas((l) => l && l.map((x) => (x === tabla ? { ...x, columnas } : x))), fallo);
  }

  function ver(tabla: Tabla) {
    const que = mirar(clase, tabla);
    setMirada(claveDe(tabla));
    setTexto(que);
    // En DynamoDB leer la tabla cuesta: solo se deja escrita.
    if (clase !== "Dynamo") void ejecutar(que);
    void abrirTabla(tabla);
  }

  const esquemas = new Set(tablas?.map((x) => x.esquema));
  return (
    <Pantalla
      fija
      {...marco}
      acciones={
        <>
          {acciones}
          {corriendo ? (
            <Boton onClick={() => void puente.basesDetener(id).catch(fallo)}>
              <Square size={16} aria-hidden="true" /> {t.detener}
            </Boton>
          ) : (
            <Boton variante="principal" title={t.atajo} disabled={texto.trim() === "" || porConfirmar !== null} onClick={() => void ejecutar(texto)}>
              <Play size={16} aria-hidden="true" /> {t.ejecutar}
            </Boton>
          )}
        </>
      }
    >
      {avisos}
      <div className="lado-a-lado bases">
        <Tarjeta
          titulo={t.tablas}
          aparte={
            <Boton className="boton-icono boton-liso" aria-label={t.releer} title={t.releer} onClick={() => void leerTablas()}>
              <RefreshCw size={16} aria-hidden="true" />
            </Boton>
          }
          pie={otras}
          className="bases-tablas"
        >
          <div className="recorre">
            {!tablas && !error && <p role="status">{t.leyendo}</p>}
            {tablas?.length === 0 && <p>{t.sinTablas}</p>}
            <ul className="bases-lista">
              {tablas?.map((x) => (
                <li key={claveDe(x)}>
                  <button type="button" className="renglon" aria-current={mirada === claveDe(x) ? "true" : undefined} disabled={corriendo} title={t.verFilas} onClick={() => ver(x)}>
                    <Table2 size={16} aria-hidden="true" />
                    <span className="renglon-texto">
                      <span>
                        {esquemas.size > 1 && `${x.esquema}.`}
                        {x.nombre} {x.vista && <small>{t.vista}</small>}
                      </span>
                    </span>
                  </button>
                  {mirada === claveDe(x) && x.columnas.length > 0 && (
                    <dl className="bases-columnas">
                      {x.columnas.map((c) => (
                        <div key={c.nombre}>
                          <dt>{c.nombre}</dt>
                          <dd>{c.tipo}</dd>
                        </div>
                      ))}
                    </dl>
                  )}
                </li>
              ))}
            </ul>
          </div>
        </Tarjeta>
        <div className="bases-derecha">
          <Tarjeta className="bases-consulta">
            <textarea
              className="entrada"
              aria-label={t.consulta}
              rows={4}
              spellCheck={false}
              placeholder={clase === "Dynamo" ? t.consultaDynamo : t.consultaEjemplo}
              value={texto}
              onChange={(e) => {
                setTexto(e.target.value);
                setPorConfirmar(null);
              }}
              onKeyDown={(e) => {
                if (e.key !== "Enter" || !(e.ctrlKey || e.metaKey)) return;
                e.preventDefault();
                void ejecutar(texto);
              }}
            />
            {clase === "Dynamo" && ficha.donde.tipo === "Dynamo" && !ficha.donde.dato.local && <p className="apoyo">{t.costo}</p>}
          </Tarjeta>
          <Tarjeta vidrio="denso" className="bases-resultado" aria-label={t.resultado} pie={prestar}>
            {(error ?? falloDeFuera) && <p role="alert">{error ?? falloDeFuera}</p>}
            {porConfirmar !== null ? (
              <div className="casilla pregunta-seguro" role="alertdialog" aria-label={t.pideTitulo(ficha.nombre)}>
                <strong>{t.pideTitulo(ficha.nombre)}</strong>
                <pre className="comando">{visible(porConfirmar)}</pre>
                <p>{t.pideDetalle}</p>
                <div>
                  <Boton variante="grana" onClick={() => void ejecutar(porConfirmar, true)}>
                    {t.siEjecutar}
                  </Boton>
                  <Boton autoFocus onClick={() => setPorConfirmar(null)}>
                    {t.noEjecutar}
                  </Boton>
                </div>
              </div>
            ) : corriendo ? (
              <p role="status">{t.ejecutando}</p>
            ) : filas ? (
              <Resultado filas={filas} />
            ) : (
              !error && <p className="apoyo">{t.sinConsulta}</p>
            )}
          </Tarjeta>
        </div>
      </div>
    </Pantalla>
  );
}

function Resultado({ filas: { columnas, filas, cambiadas, cortado, tardo } }: { filas: Filas }) {
  return (
    <>
      <header className="tarjeta-titulo" role="status">
        <h2>{cambiadas === null || columnas.length > 0 ? t.filas(filas.length) : t.cambiadas(cambiadas)}</h2>
        <small>{t.tardo(tardo)}</small>
      </header>
      {cortado && <p className="apoyo">{t.cortado}</p>}
      {columnas.length > 0 && (
        <div className="bases-filas recorre" tabIndex={0} role="region" aria-label={t.resultado}>
          <table>
            <thead>
              <tr>
                {columnas.map((c, i) => (
                  <th key={i} scope="col">
                    {visible(c)}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {filas.map((fila, i) => (
                <tr key={i}>
                  {fila.map((celda, j) => (
                    <td key={j} className={celda === null ? "nulo" : undefined}>
                      {celda === null ? t.nulo : visible(celda)}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </>
  );
}
