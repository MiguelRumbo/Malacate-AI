import { FileText } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import type { Cambios as Lista, Detalle, Envio, Ia, Linea, Nota, Periodo, Revisor } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Cuenta } from "../../ui/Cuenta";
import { Menu } from "../../ui/Menu";
import { Pestanas } from "../../ui/Pestanas";
import { Codigo, numeroDe } from "../../ui/Codigo";
import { Notas } from "./Notas";
import "./cambios.css";

const t = textos.cambios;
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
  /** Los que traen las CLI de este proyecto. Vacío: no se ofrecen. */
  revisores: { ia: Ia; cual: Revisor }[];
  /** Otra lectura de `cambios` cambia esto: el archivo abierto se vuelve a leer. */
  version: number;
};

/** Se usa con `key` del hilo. */
export function Cambios({ puente, hilo, principal, periodo, alPeriodo, cambios, error, envio, revisores, version }: Props) {
  const [elegido, setElegido] = useState<string | null>(null);
  const [detalle, setDetalle] = useState<{ ruta: string; datos: Detalle } | null>(null);
  const [fallo, setFallo] = useState<string | null>(null);
  const [linea, setLinea] = useState<Linea | null>(null);
  const [notas, setNotas] = useState<Nota[]>([]);
  const [cuantos, setCuantos] = useState(POR_PAGINA);

  const archivos = cambios?.archivos ?? [];
  const actual = archivos.find((a) => a.ruta === elegido) ?? archivos[0];
  const ruta = actual?.ruta;
  const antes = actual?.antes ?? null;

  const leerNotas = useCallback(() => puente.notas(hilo).then(setNotas), [puente, hilo]);
  useEffect(() => void leerNotas().catch((e) => setFallo(explicar(e))), [leerNotas]);

  useEffect(() => {
    if (ruta === undefined) return;
    let vivo = true;
    setFallo(null);
    puente.detalle(hilo, periodo, ruta, antes).then(
      (datos) => vivo && setDetalle({ ruta, datos }),
      (e) => vivo && setFallo(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente, hilo, periodo, ruta, antes, version]);
  useEffect(() => setLinea(null), [ruta, periodo]);

  function revisar(id: string) {
    const { ia, cual } = revisores.find((r) => `${r.ia} ${r.cual}` === id)!;
    setFallo(null);
    // Solo mira, en Plan. El texto es para la IA que releve si esa se queda sin cuota.
    puente.enviar(hilo, { texto: t.revisar.pedido[cual], ia, modelo: null, esfuerzo: null, modo: "Plan", tarea: "Revisar", revisor: cual }).catch((e) => setFallo(explicar(e)));
  }

  const opciones = (principal ? (["UltimoTurno", "SinGuardar"] as const) : (["UltimoTurno", "TodoElHilo", "SinGuardar"] as const)).map((id) => ({ id, nombre: t.periodos[id] }));
  const suma = (cual: "mas" | "menos") => archivos.reduce((n, a) => n + (a[cual] ?? 0), 0);
  return (
    <div className="cambios">
      <div className="cambios-cabecera">
        <Pestanas<Periodo> juntas etiqueta={t.desde} opciones={opciones} valor={periodo} alElegir={alPeriodo} />
        <Cuenta mas={suma("mas")} menos={suma("menos")} />
      </div>
      {error ? <p role="alert">{error}</p> : !cambios ? <p>{t.leyendo}</p> : !archivos.length && <p>{t.vacio}</p>}
      {archivos.length > 0 && revisores.length > 0 && (
        <Menu
          etiqueta={t.revisar.etiqueta}
          rotulo={t.revisar.etiqueta}
          valor=""
          opciones={revisores.map(({ ia, cual }) => ({ id: `${ia} ${cual}`, ia, nombre: t.revisar.nombre(textos.ias[ia], cual), detalle: t.revisar.detalle }))}
          alElegir={revisar}
        />
      )}
      {archivos.length > 0 && (
        <ul className="cambios-lista" aria-label={t.archivos}>
          {archivos.slice(0, cuantos).map((a) => (
            <li key={a.ruta}>
              <button type="button" aria-current={a.ruta === ruta ? "true" : undefined} onClick={() => setElegido(a.ruta)}>
                <FileText size={15} aria-hidden="true" />
                <code title={visible(a.ruta)}>{visible(a.ruta)}</code>
                {a.clase !== "Cambiado" && <small>{t.clases[a.clase]}</small>}
                <Cuenta {...a} />
              </button>
            </li>
          ))}
        </ul>
      )}
      {archivos.length > cuantos && <Boton onClick={() => setCuantos(cuantos + POR_PAGINA)}>{t.verMas}</Boton>}
      {cambios && cambios.total > archivos.length && <p>{t.primeros(archivos.length, cambios.total)}</p>}
      {fallo && <p role="alert">{fallo}</p>}
      {actual && detalle && detalle.ruta === ruta && (
        <section className="cambios-archivo" aria-label={visible(actual.ruta)}>
          <h3>{visible(actual.ruta)}</h3>
          {actual.antes && <p>{t.antes(visible(actual.antes))}</p>}
          <Codigo key={`${ruta} ${periodo}`} detalle={detalle.datos} alSenalar={setLinea} senalada={linea && { clase: linea.clase, numero: numeroDe(linea) }}>
            {linea && (
              <Comentario
                key={`${linea.clase} ${numeroDe(linea)}`}
                linea={linea}
                puedeEnviar={!!envio}
                alCerrar={() => setLinea(null)}
                alGuardar={async (texto, yEnviar) => {
                  await puente.anotar(hilo, { tipo: "Linea", dato: { ruta: actual.ruta, clase: linea.clase, numero: numeroDe(linea), codigo: linea.texto } }, texto);
                  if (yEnviar && envio) await puente.enviarNotas(hilo, { ...envio, texto: "" });
                  await leerNotas();
                }}
              />
            )}
          </Codigo>
        </section>
      )}
      <Notas puente={puente} hilo={hilo} notas={notas} releer={leerNotas} envio={envio} />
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
    <div className="comentario">
      <div>
        <strong>{titulo}</strong>
        <small>{t.noGithub}</small>
      </div>
      <textarea aria-label={titulo} placeholder={t.marcador} rows={3} autoFocus value={texto} onChange={(e) => setTexto(e.target.value)} />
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
