import { ArrowLeft, FileText } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import type { Candidata, Comparacion, Detalle, Quedo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Codigo } from "../../ui/Codigo";
import { Cuenta } from "../../ui/Cuenta";
import { Pantalla } from "../../ui/Pantalla";
import { Respuesta } from "../../ui/Respuesta";
import { Tarjeta } from "../../ui/Tarjeta";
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
  const dato = !eleccion
    ? !c.en_marcha
      ? t.titulo
      : c.piden.length
        ? t.piden
        : t.trabajan
    : elegida?.quien && eleccion.tipo === "Una"
      ? c.ensaya
        ? textos.ensayo.elegiste(eleccion.dato, elegida.con_regla === true)
        : t.elegiste(eleccion.dato, textos.ias[elegida.quien.ia])
      : t.quedan[eleccion.tipo === "LasDos" ? "LasDos" : "Ninguna"];
  const detalle = !eleccion ? (c.en_marcha ? (c.piden.length ? t.pidenDetalle : t.trabajanDetalle) : c.ensaya ? textos.ensayo.elige : t.detalle) : eleccion.tipo === "LasDos" ? undefined : t.quedanDetalle;
  const notas = [c.sin_guardar > 0 && !eleccion && textos.abrirHilo.sinGuardar(c.sin_guardar), incompleta && !eleccion && t.noCuenta].filter(Boolean);
  return (
    <Pantalla
      className="comparar"
      sobre={`${visible(c.titulo)}, ${textos.inicio.en(visible(proyecto))}`}
      dato={<span role="status">{dato}</span>}
      detalle={detalle}
      acciones={
        <>
          {!eleccion && !c.en_marcha && sirven.some((p) => p.falla) && (
            <Boton disabled={ocupado} title={t.seguirDetalle} onClick={() => void hacer(() => puente.seguirComparacion(c.id))}>
              {t.seguir}
            </Boton>
          )}
          {c.en_marcha && (
            <Boton disabled={ocupado} onClick={() => void hacer(() => puente.detenerComparacion(c.id))}>
              {t.detener}
            </Boton>
          )}
          <Boton onClick={alVolver}>
            <ArrowLeft size={16} aria-hidden="true" /> {textos.ajustes.volver}
          </Boton>
        </>
      }
    >
      {error && (
        <p className="vidrio denso aviso-suelto" role="alert">
          {error}
        </p>
      )}
      {c.en_marcha && permisos}
      {eleccion && !repaso && <Leccion puente={puente} comparacion={c} />}
      <Tarjeta className="comparar-encargo">
        <p>{visible(c.objetivo)}</p>
        {c.ensaya && (
          <p className="apoyo">
            {textos.ensayo.regla} <q>{visible(c.ensaya.regla)}</q>
          </p>
        )}
        {notas.length > 0 && <small>{notas.join(" ")}</small>}
      </Tarjeta>
      <div className="lado-a-lado comparar-partes">
        {c.partes.map((parte) => (
          <Parte
            key={parte.letra}
            puente={puente}
            comparacion={c.id}
            parte={parte}
            enMarcha={c.en_marcha}
            quedo={eleccion && (eleccion.tipo === "LasDos" || (eleccion.tipo === "Una" && eleccion.dato === parte.letra))}
            ocupado={ocupado}
            alElegir={() => elegir({ tipo: "Una", dato: parte.letra })}
            alVerHilo={alVerHilo}
          />
        ))}
      </div>
      {!eleccion && !c.en_marcha && (
        <div className="vidrio denso aviso-suelto">
          <span>{t.papelera}</span>
          <div className="campo-acciones">
            <Boton disabled={ocupado} onClick={() => elegir({ tipo: "Ninguna" })}>
              {t.ninguna}
            </Boton>
            {sirven.length > 1 && (
              <Boton disabled={ocupado} onClick={() => elegir({ tipo: "LasDos" })}>
                {t.lasDos}
              </Boton>
            )}
          </div>
        </div>
      )}
    </Pantalla>
  );
}

type PropsParte = {
  puente: Puente;
  comparacion: number;
  parte: Candidata;
  enMarcha: boolean;
  /** `null`: falta elegir. `false`: está en la papelera. */
  quedo: boolean | null;
  ocupado: boolean;
  alElegir: () => void;
  alVerHilo: (hilo: number) => void;
};

function Parte({ puente, comparacion, parte, enMarcha, quedo, ocupado, alElegir, alVerHilo }: PropsParte) {
  const [viendo, setViendo] = useState(false);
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
    <Tarjeta
      vidrio="denso"
      className={`comparar-parte ${quien ? `ia-${quien.ia}` : ""}`}
      aria-label={t.opcion(letra)}
      pie={
        falla?.tipo !== "SinAbrir" &&
        !enMarcha && (
          <>
            {quedo === null && (
              <Boton variante="principal" disabled={ocupado} onClick={alElegir}>
                {t.elegir(letra)}
              </Boton>
            )}
            {quedo && hilo !== null && (
              <Boton variante="principal" onClick={() => alVerHilo(hilo)}>
                {t.abrirHilo}
              </Boton>
            )}
            {archivos.length > 0 && (
              <Boton aria-label={`${viendo ? t.ocultarCambios : t.verCambios}: ${letra}`} aria-expanded={viendo} onClick={() => setViendo(!viendo)}>
                {viendo ? t.ocultarCambios : t.verCambios}
              </Boton>
            )}
            {quedo === false && <small>{t.enPapelera}</small>}
          </>
        )
      }
    >
      <header>
        <span className="comparar-letra" aria-hidden="true">
          {letra}
        </span>
        <div>
          <h2 className={quien ? undefined : "solo-lectores"}>{quien ? textos.ias[quien.ia] : t.opcion(letra)}</h2>
          <small>
            {[falla ? t.fallas[falla.tipo] : enMarcha ? null : t.termino, parte.con_regla !== null && (parte.con_regla ? textos.ensayo.con : textos.ensayo.sin), cambios && t.archivos(cambios.total)].filter(Boolean).join(", ")}
          </small>
        </div>
      </header>
      {falla?.tipo === "Error" && <p>{visible(falla.dato)}</p>}
      {parte.resumen ? <Respuesta texto={parte.resumen} /> : falla?.tipo !== "SinAbrir" && !enMarcha && <p className="apoyo">{t.sinResumen}</p>}
      {falla?.tipo !== "SinAbrir" && !enMarcha && !cambios && <p className="apoyo">{t.sinLeer}</p>}
      {cambios && !archivos.length && <p className="apoyo">{t.sinArchivos}</p>}
      {viendo && (
        <>
          <h3>{t.listaArchivos}</h3>
          <ul className="lista">
            {archivos.map((a, i) => (
              <li key={i}>
                <button type="button" className="renglon comparar-archivo" aria-expanded={abierto === i} onClick={() => setAbierto(abierto === i ? null : i)}>
                  <FileText size={16} aria-hidden="true" />
                  <code>{visible(a.ruta)}</code>
                  <Cuenta {...a} />
                </button>
                {abierto === i && detalle?.archivo === i && <Codigo detalle={detalle.datos} />}
              </li>
            ))}
          </ul>
          {cambios && cambios.total > archivos.length && <small>{textos.cambios.primeros(archivos.length, cambios.total)}</small>}
        </>
      )}
      {error && <p role="alert">{error}</p>}
    </Tarjeta>
  );
}
