import { RefreshCw } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import type { Conexion, Filas, Tabla } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { visible } from "../../ui/BloqueGrana";
import "../../ui/Campo.css";
import { explicarBases, tipoDe } from "./explicar";
import { claseDe, mirar } from "./palabras";

const t = textos.bases;

type Props = { puente: Puente; conexion: Conexion; alCerrarse: () => Promise<void> };

export function Consultar({ puente, conexion, alCerrarse }: Props) {
  const { id, ficha } = conexion;
  const clase = claseDe(ficha.donde);
  const [tablas, setTablas] = useState<Tabla[] | null>(null);
  const [texto, setTexto] = useState("");
  const [corriendo, setCorriendo] = useState(false);
  // Lo que espera un sí, tal como se va a ejecutar.
  const [porConfirmar, setPorConfirmar] = useState<string | null>(null);
  const [filas, setFilas] = useState<Filas | null>(null);
  const [error, setError] = useState<string | null>(null);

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

  function ver(tabla: Tabla) {
    const que = mirar(clase, tabla);
    setTexto(que);
    // En DynamoDB leer la tabla cuesta: solo se deja escrita.
    if (clase !== "Dynamo") void ejecutar(que);
  }

  async function abrirTabla(tabla: Tabla) {
    if (tabla.columnas.length > 0) return;
    await puente.basesColumnas(id, tabla.nombre).then((columnas) => setTablas((l) => l && l.map((x) => (x === tabla ? { ...x, columnas } : x))), fallo);
  }

  const esquemas = new Set(tablas?.map((x) => x.esquema));
  return (
    <div className="bases-abierta">
      <section className="bases-tablas">
        <header>
          <h3>{t.tablas}</h3>
          <button type="button" className="bases-icono" aria-label={t.releer} title={t.releer} onClick={() => void leerTablas()}>
            <RefreshCw size={14} aria-hidden="true" />
          </button>
        </header>
        <div>
          {!tablas && !error && <p>{t.conectando}</p>}
          {tablas?.length === 0 && <p>{t.sinTablas}</p>}
          <ul>
            {tablas?.map((x) => (
              <li key={`${x.esquema}.${x.nombre}`}>
                <details onToggle={(e) => e.currentTarget.open && void abrirTabla(x)}>
                  <summary>
                    {esquemas.size > 1 && `${x.esquema}.`}
                    {x.nombre} {x.vista && <small>{t.vista}</small>}
                  </summary>
                  <ul>
                    {x.columnas.map((c) => (
                      <li key={c.nombre}>
                        <span>{c.nombre}</span>
                        <small>{c.tipo}</small>
                      </li>
                    ))}
                  </ul>
                  <Boton disabled={corriendo} onClick={() => ver(x)}>
                    {t.verFilas}
                  </Boton>
                </details>
              </li>
            ))}
          </ul>
        </div>
      </section>
      <section className="bases-consulta">
        <label className="campo">
          <span>{t.consulta}</span>
          <textarea
            rows={6}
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
        </label>
        {clase === "Dynamo" && ficha.donde.tipo === "Dynamo" && !ficha.donde.dato.local && <small>{t.costo}</small>}
        {porConfirmar === null ? (
          <div className="partida-botones">
            <Boton variante="principal" disabled={corriendo || texto.trim() === ""} onClick={() => void ejecutar(texto)}>
              {corriendo ? t.ejecutando : t.ejecutar}
            </Boton>
            {corriendo ? <Boton onClick={() => void puente.basesDetener(id).catch(fallo)}>{t.detener}</Boton> : <small>{t.atajo}</small>}
          </div>
        ) : (
          <div className="partida-seguro">
            <strong>{t.pideTitulo(ficha.nombre)}</strong>
            <pre>{visible(porConfirmar)}</pre>
            <p>{t.pideDetalle}</p>
            <div className="partida-botones">
              <Boton onClick={() => void ejecutar(porConfirmar, true)}>{t.siEjecutar}</Boton>
              <Boton onClick={() => setPorConfirmar(null)}>{t.noEjecutar}</Boton>
            </div>
          </div>
        )}
        {error && <p role="alert">{error}</p>}
        {filas && <Resultado filas={filas} />}
      </section>
    </div>
  );
}

function Resultado({ filas: { columnas, filas, cambiadas, cortado, tardo } }: { filas: Filas }) {
  return (
    <>
      <small role="status">{cambiadas === null || columnas.length > 0 ? t.filas(filas.length, tardo) : t.cambiadas(cambiadas, tardo)}</small>
      {cortado && <small>{t.cortado}</small>}
      {columnas.length > 0 && (
        <div className="bases-filas" tabIndex={0} role="region" aria-label={t.resultado}>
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
