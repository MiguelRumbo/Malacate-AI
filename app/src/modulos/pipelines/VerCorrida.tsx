import { useState, type FormEvent, type ReactNode } from "react";
import type { Corrida, Hilo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { AvisoEstado } from "../../ui/AvisoEstado";
import { BloqueGrana, visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Cuenta } from "../../ui/Cuenta";
import { Respuesta } from "../../ui/Respuesta";
import { explicarPipeline, nombrePaso, sigue } from "./palabras";
import { Pasos } from "./Pasos";

const t = textos.pipelines;
const MOSTRADOS = 12;

export type DeCorrida = {
  puente: Puente;
  /** Lo que pide su hilo mientras trabaja. */
  permisos: (hilo: number) => ReactNode;
  /** Sin esto, quien la enseña ya está en el hilo o tiene su propio botón. */
  alVerHilo?: (hilo: number) => void;
  alVerCambios: (hilo: number) => void;
  alPublicar: (hilo: number) => void;
};

type Props = DeCorrida & { corrida: Corrida; hilo?: Hilo; alCambiar: () => Promise<void> };

/** Se usa con `key` de la corrida. */
export function VerCorrida({ puente, corrida: c, hilo, permisos, alVerHilo, alVerCambios, alPublicar, alCambiar }: Props) {
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [nota, setNota] = useState<string | null>(null);
  const [dejando, setDejando] = useState(false);
  const e = c.estado;
  const paso = c.pasos[c.va];
  const abrir = alVerHilo && c.hilo !== null && hilo && <Boton onClick={() => alVerHilo(c.hilo!)}>{t.abrirHilo}</Boton>;

  async function hacer(accion: () => Promise<unknown>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await accion();
      setNota(null);
    } catch (falla) {
      setError(explicarPipeline(falla));
    }
    await alCambiar();
    setOcupado(false);
  }
  const boton = (rotulo: string, accion: () => Promise<unknown>, variante?: "principal" | "grana") => (
    <Boton variante={variante} aria-disabled={ocupado} onClick={() => void hacer(accion)}>
      {rotulo}
    </Boton>
  );
  const saltar = boton(t.saltar, () => puente.saltarPaso(c.id));
  const repetir = boton(t.repetir, () => puente.repetirCorrida(c.id));

  function corregir(evento: FormEvent) {
    evento.preventDefault();
    if (nota?.trim()) void hacer(() => puente.corregirCorrida(c.id, nota));
  }

  return (
    <div className="corrida">
      <blockquote>{visible(c.objetivo)}</blockquote>
      <Pasos pasos={c.pasos} corrida={c} />
      {e.tipo === "EnMarcha" && c.sin_guardar > 0 && <p>{textos.abrirHilo.sinGuardar(c.sin_guardar)}</p>}
      {e.tipo === "EnMarcha" && (
        <>
          <p role="status">{paso && t.enPaso(nombrePaso(paso))}</p>
          {paso?.tipo === "Comprobar" && <code>{visible(paso.dato.orden)}</code>}
          {c.hilo !== null && permisos(c.hilo)}
          <div className="equipo-botones">
            {abrir}
            {boton(t.detener, () => puente.detenerCorrida(c.id))}
          </div>
        </>
      )}
      {e.tipo === "Espera" && (
        <BloqueGrana
          titulo={t.espera[e.dato.que](visible(c.titulo))}
          acciones={
            <>
              {e.dato.que === "Publicar" ? (
                <>
                  {c.hilo !== null && (
                    <Boton variante="grana" onClick={() => alPublicar(c.hilo!)}>
                      {t.irAPublicar}
                    </Boton>
                  )}
                  {boton(t.sinPublicar, () => puente.saltarPaso(c.id))}
                </>
              ) : (
                boton(e.dato.que === "VistoBueno" ? t.aprobar : t.aprobarAsi, () => puente.aprobarCorrida(c.id, e.dato.huella), "grana")
              )}
              {nota === null && <Boton onClick={() => setNota("")}>{t.pedirCambio}</Boton>}
              {e.dato.cambios && e.dato.cambios.total > 0 && c.hilo !== null && <Boton onClick={() => alVerCambios(c.hilo!)}>{t.verCambios}</Boton>}
              {abrir}
            </>
          }
        >
          {e.dato.resumen ? (
            <div className="corrida-resumen" tabIndex={0} role="region" aria-label={t.loQueDijo}>
              <Respuesta texto={e.dato.resumen} />
            </div>
          ) : (
            <p>{t.sinResumen}</p>
          )}
          {e.dato.cambios ? (
            e.dato.cambios.total > 0 && (
              <ul className="corrida-archivos" aria-label={textos.comparar.listaArchivos}>
                {e.dato.cambios.archivos.slice(0, MOSTRADOS).map((a) => (
                  <li key={a.ruta}>
                    <code>{visible(a.ruta)}</code> <Cuenta {...a} />
                  </li>
                ))}
                {e.dato.cambios.total > MOSTRADOS && <li>{textos.cambios.primeros(MOSTRADOS, e.dato.cambios.total)}</li>}
              </ul>
            )
          ) : (
            <p>{textos.comparar.sinLeer}</p>
          )}
        </BloqueGrana>
      )}
      {e.tipo === "Detenida" && (
        <AvisoEstado
          titulo={t.causa[e.dato.tipo](paso ? visible(nombrePaso(paso)) : "")}
          conservado={t.conservado}
          sigue={e.dato.tipo === "SinEnviar" ? explicar(e.dato.dato) : t.decide}
          ia={e.dato.tipo === "Hilo" ? (hilo?.ia ?? undefined) : undefined}
          acciones={
            <>
              {(e.dato.tipo === "Comando" || e.dato.tipo === "Tarde") && boton(t.queLoCorrija, () => puente.corregirCorrida(c.id, ""), "principal")}
              {repetir}
              {c.hilo !== null && saltar}
              {abrir}
            </>
          }
        >
          {e.dato.tipo === "Comando" && e.dato.dato.salida && <pre>{visible(e.dato.dato.salida)}</pre>}
        </AvisoEstado>
      )}
      {!sigue(c) && abrir && <div className="equipo-botones">{abrir}</div>}
      {nota !== null && e.tipo === "Espera" && (
        <form className="formulario" onSubmit={corregir}>
          <label className="campo">
            <span>{t.queCambiar}</span>
            <textarea autoFocus rows={3} maxLength={4000} value={nota} onChange={(x) => setNota(x.target.value)} />
          </label>
          <div className="equipo-botones">
            <Boton type="submit" variante="principal" disabled={!nota.trim() || ocupado}>
              {t.enviarCambio}
            </Boton>
            <Boton onClick={() => setNota(null)}>{t.cancelar}</Boton>
          </div>
        </form>
      )}
      {error && <p role="alert">{error}</p>}
      {sigue(c) &&
        (dejando ? (
          <div key="seguro" className="equipo-botones" role="group" aria-label={t.dejarSeguro}>
            <span>{t.dejarSeguro}</span>
            <Boton autoFocus onClick={() => setDejando(false)}>
              {t.no}
            </Boton>
            {boton(t.si, () => puente.dejarCorrida(c.id))}
          </div>
        ) : (
          <div key="dejar" className="equipo-botones corrida-dejar">
            <Boton onClick={() => setDejando(true)}>{t.dejar}</Boton>
          </div>
        ))}
    </div>
  );
}
