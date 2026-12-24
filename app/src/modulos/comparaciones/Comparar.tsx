import { ArrowLeft, Check, FileText, TriangleAlert } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import type { Candidata, Comparacion, Detalle, Quedo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Codigo } from "../../ui/Codigo";
import { Cuenta } from "../../ui/Cuenta";
import { MarcaEstado } from "../../ui/MarcaEstado";
import { Respuesta } from "../../ui/Respuesta";
import { Leccion } from "./Leccion";
import "./comparar.css";

const t = textos.comparar;
const MOSTRADOS = 30;

type Props = {
  puente: Puente;
  comparacion: Comparacion;
  proyecto: string;
  /** Lo que piden mientras trabajan. */
  permisos: ReactNode;
  /** Se abre desde la lección que ya dejó. */
  repaso: boolean;
  alElegido: (comparacion: Comparacion) => void;
  alVolver: () => void;
  alVerHilo: (hilo: number) => void;
};

/** Se usa con `key` de la comparación. Sin elegir, aquí no llega qué IA hizo cuál: no hay nada que esconder. */
export function Comparar({ puente, comparacion: c, proyecto, permisos, repaso, alElegido, alVolver, alVerHilo }: Props) {
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const eleccion = c.eleccion;
  const incompleta = c.partes.some((p) => p.falla);
  const sirven = c.partes.filter((p) => p.falla?.tipo !== "SinAbrir");

  async function hacer(que: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await que();
    } catch (e) {
      setError(explicar(e));
    }
    setOcupado(false);
  }
  const elegir = (quedo: Quedo) => void hacer(async () => alElegido(await puente.elegirComparada(c.id, quedo)));

  const elegida = eleccion?.tipo === "Una" ? c.partes.find((p) => p.letra === eleccion.dato) : undefined;
  return (
    <div className="comparar">
      <header>
        <Boton aria-label={t.volver} title={t.volver} onClick={alVolver}>
          <ArrowLeft size={16} aria-hidden="true" />
        </Boton>
        <div>
          <strong>{visible(c.titulo)}</strong>
          <small>{c.ensaya ? textos.ensayo.donde(proyecto) : t.donde(proyecto)}</small>
        </div>
        <small>{t.gasto}</small>
      </header>
      <div className="comparar-hoja">
        {!eleccion && !c.en_marcha && (
          <>
            <h1>{t.titulo}</h1>
            <p>
              {c.ensaya ? textos.ensayo.elige : t.detalle} {t.tapado}
            </p>
          </>
        )}
        {eleccion && (
          <div role="status">
            <h1>{elegida?.quien && eleccion.tipo === "Una" ? (c.ensaya ? textos.ensayo.elegiste(eleccion.dato, elegida.con_regla === true) : t.elegiste(eleccion.dato, textos.ias[elegida.quien.ia])) : t.quedan[eleccion.tipo === "LasDos" ? "LasDos" : "Ninguna"]}</h1>
            {eleccion.tipo !== "LasDos" && <p>{t.quedanDetalle}</p>}
          </div>
        )}
        {eleccion && !repaso && <Leccion puente={puente} comparacion={c} />}
        <blockquote>{visible(c.objetivo)}</blockquote>
        {c.ensaya && (
          <p>
            {textos.ensayo.regla} <q>{visible(c.ensaya.regla)}</q>
          </p>
        )}
        {c.sin_guardar > 0 && !eleccion && <p>{textos.abrirHilo.sinGuardar(c.sin_guardar)}</p>}
        {c.en_marcha && (
          <section className="comparar-marcha" aria-live="polite">
            <h1>
              <MarcaEstado marca={c.piden.length ? "teNecesita" : "trabajando"} /> {c.piden.length ? t.piden : t.trabajan}
            </h1>
            <p>{c.piden.length ? t.pidenDetalle : t.trabajanDetalle}</p>
            {permisos}
            <Boton disabled={ocupado} onClick={() => void hacer(() => puente.detenerComparacion(c.id))}>
              {t.detener}
            </Boton>
          </section>
        )}
        {incompleta && !eleccion && <p>{t.noCuenta}</p>}
        <div className="comparar-partes">
          {c.partes.map((parte) => (
            <Parte
              key={parte.letra}
              puente={puente}
              comparacion={c.id}
              parte={parte}
              quedo={eleccion && (eleccion.tipo === "LasDos" || (eleccion.tipo === "Una" && eleccion.dato === parte.letra))}
              ocupado={ocupado}
              alElegir={() => elegir({ tipo: "Una", dato: parte.letra })}
              alVerHilo={alVerHilo}
            />
          ))}
        </div>
        {error && <p role="alert">{error}</p>}
        {!eleccion && !c.en_marcha && (
          <footer>
            <Boton disabled={ocupado} onClick={() => elegir({ tipo: "Ninguna" })}>
              {t.ninguna}
            </Boton>
            {sirven.length > 1 && (
              <Boton disabled={ocupado} onClick={() => elegir({ tipo: "LasDos" })}>
                {t.lasDos}
              </Boton>
            )}
            {sirven.some((p) => p.falla) && (
              <Boton disabled={ocupado} title={t.seguirDetalle} onClick={() => void hacer(() => puente.seguirComparacion(c.id))}>
                {t.seguir}
              </Boton>
            )}
            <small>{t.papelera}</small>
          </footer>
        )}
      </div>
    </div>
  );
}

type PropsParte = {
  puente: Puente;
  comparacion: number;
  parte: Candidata;
  /** `null`: falta elegir. `false`: está en la papelera. */
  quedo: boolean | null;
  ocupado: boolean;
  alElegir: () => void;
  alVerHilo: (hilo: number) => void;
};

function Parte({ puente, comparacion, parte, quedo, ocupado, alElegir, alVerHilo }: PropsParte) {
  const [abierto, setAbierto] = useState<number | null>(null);
  const [detalle, setDetalle] = useState<{ archivo: number; datos: Detalle } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { letra, cambios, falla, quien, hilo } = parte;
  const archivos = cambios?.archivos.slice(0, MOSTRADOS) ?? [];

  useEffect(() => {
    if (abierto === null) return;
    let vivo = true;
    setError(null);
    puente.detalleComparado(comparacion, letra, abierto).then(
      (datos) => vivo && setDetalle({ archivo: abierto, datos }),
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente, comparacion, letra, abierto]);

  return (
    <section className={`comparar-parte ${quien ? `ia-${quien.ia}` : ""}`} aria-label={t.opcion(letra)}>
      <header>
        <span className="comparar-letra" aria-hidden="true">
          {letra}
        </span>
        <div>
          <h2>{t.opcion(letra)}</h2>
          <small>
            {quien && (
              <>
                <span className="punto" aria-hidden="true" /> {t.hizo(textos.ias[quien.ia])} ·{" "}
              </>
            )}
            {parte.con_regla !== null && `${parte.con_regla ? textos.ensayo.con : textos.ensayo.sin} · `}
            {cambios && t.archivos(cambios.total)}
          </small>
        </div>
        <span className="comparar-estado">
          {falla ? <TriangleAlert size={15} aria-hidden="true" /> : <Check size={15} aria-hidden="true" />} {falla ? t.fallas[falla.tipo] : t.termino}
        </span>
      </header>
      {falla?.tipo === "Error" && <p>{visible(falla.dato)}</p>}
      {parte.resumen ? <Respuesta texto={parte.resumen} /> : falla?.tipo !== "SinAbrir" && <p>{t.sinResumen}</p>}
      {falla?.tipo !== "SinAbrir" && (
        <>
          <h3>{t.listaArchivos}</h3>
          {!cambios ? <p>{t.sinLeer}</p> : !archivos.length && <p>{t.sinArchivos}</p>}
          <ul>
            {archivos.map((a, i) => (
              <li key={i}>
                <button type="button" aria-expanded={abierto === i} onClick={() => setAbierto(abierto === i ? null : i)}>
                  <FileText size={15} aria-hidden="true" />
                  <code>{visible(a.ruta)}</code>
                  <Cuenta {...a} />
                </button>
                {abierto === i && detalle?.archivo === i && <Codigo detalle={detalle.datos} />}
              </li>
            ))}
          </ul>
          {cambios && cambios.total > archivos.length && <p>{textos.cambios.primeros(archivos.length, cambios.total)}</p>}
          {error && <p role="alert">{error}</p>}
          <footer>
            {quedo === null && (
              <Boton disabled={ocupado} onClick={alElegir}>
                {t.elegir(letra)}
              </Boton>
            )}
            {quedo && hilo !== null && (
              <Boton variante="principal" onClick={() => alVerHilo(hilo)}>
                {t.abrirHilo}
              </Boton>
            )}
            {quedo === false && <small>{t.enPapelera}</small>}
            {archivos.length > 0 && (
              <Boton aria-label={`${abierto === null ? t.verCambios : t.ocultarCambios}: ${letra}`} onClick={() => setAbierto(abierto === null ? 0 : null)}>
                {abierto === null ? t.verCambios : t.ocultarCambios}
              </Boton>
            )}
          </footer>
        </>
      )}
    </section>
  );
}
