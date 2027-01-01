import { useState, type FormEvent, type ReactNode } from "react";
import type { Corrida, Hilo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { AvisoEstado } from "../../ui/AvisoEstado";
import { BloqueGrana, visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Cuenta } from "../../ui/Cuenta";
import { Mas, type Accion } from "../../ui/Mas";
import { Respuesta } from "../../ui/Respuesta";
import { Tarjeta } from "../../ui/Tarjeta";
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

type Props = DeCorrida & { corrida: Corrida; hilo?: Hilo; /** Con lo que se le pidió y sus pasos. En Inicio y en el hilo basta lo que espera. */ entera?: boolean; alCambiar: () => Promise<void> };

/** Se usa con `key` de la corrida. Cada parte es su propia tarjeta: quien la usa no la mete en otra. */
export function VerCorrida({ puente, corrida: c, hilo, entera, permisos, alVerHilo, alVerCambios, alPublicar, alCambiar }: Props) {
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [nota, setNota] = useState<string | null>(null);
  const [dejando, setDejando] = useState(false);
  const e = c.estado;
  const paso = c.pasos[c.va];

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

  function corregir(evento: FormEvent) {
    evento.preventDefault();
    if (nota?.trim()) void hacer(() => puente.corregirCorrida(c.id, nota));
  }

  const abrir: Accion | false = !!alVerHilo && c.hilo !== null && !!hilo && { id: "hilo", nombre: t.abrirHilo, alElegir: () => alVerHilo(c.hilo!) };
  const dejar: Accion = { id: "dejar", nombre: t.dejar, alElegir: () => setDejando(true) };
  const conCambios = e.tipo === "Espera" && !!e.dato.cambios?.total && c.hilo !== null;
  const seguro = dejando && (
    <div className="casilla pregunta-seguro" role="group" aria-label={t.dejarSeguro}>
      <p>{t.dejarSeguro}</p>
      <div>
        <Boton autoFocus onClick={() => setDejando(false)}>
          {t.no}
        </Boton>
        {boton(t.si, () => puente.dejarCorrida(c.id))}
      </div>
    </div>
  );
  const falla = error && <p role="alert">{error}</p>;

  return (
    <>
      {entera && (
        <Tarjeta
          titulo={visible(c.titulo)}
          nota={e.tipo === "EnMarcha" && paso ? <span role="status">{t.enPaso(nombrePaso(paso))}</span> : undefined}
          aparte={
            e.tipo === "EnMarcha" || !sigue(c) ? (
              <div className="corrida-botones">
                {e.tipo === "EnMarcha" && boton(t.detener, () => puente.detenerCorrida(c.id))}
                <Mas etiqueta={`${textos.menus.mas}: ${visible(c.titulo)}`} grupos={[[abrir, sigue(c) && dejar]]} />
              </div>
            ) : undefined
          }
        >
          <p className="corrida-objetivo">{visible(c.objetivo)}</p>
          <Pasos corrida={c} />
          {e.tipo === "EnMarcha" && c.sin_guardar > 0 && <p className="apoyo">{textos.abrirHilo.sinGuardar(c.sin_guardar)}</p>}
          {e.tipo === "EnMarcha" && seguro}
          {e.tipo === "EnMarcha" && falla}
        </Tarjeta>
      )}
      {entera && e.tipo === "EnMarcha" && c.hilo !== null && permisos(c.hilo)}
      {e.tipo === "Espera" && (
        <BloqueGrana
          titulo={t.espera[e.dato.que](visible(c.titulo))}
          nota={e.dato.que === "VistoBueno" ? t.vuelvoAPreguntar : undefined}
          acciones={
            nota === null &&
            !dejando && (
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
                <Boton onClick={() => setNota("")}>{t.pedirCambio}</Boton>
                <Mas etiqueta={`${textos.menus.mas}: ${visible(c.titulo)}`} grupos={[[conCambios && { id: "cambios", nombre: t.verCambios, alElegir: () => alVerCambios(c.hilo!) }, abrir, dejar]]} />
              </>
            )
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
          {nota !== null && (
            <form className="corrida-nota" onSubmit={corregir}>
              <textarea className="entrada" aria-label={t.queCambiar} placeholder={t.queCambiar} autoFocus rows={3} maxLength={4000} value={nota} onChange={(x) => setNota(x.target.value)} />
              <div className="corrida-botones">
                <Boton type="submit" variante="principal" disabled={!nota.trim() || ocupado}>
                  {t.enviarCambio}
                </Boton>
                <Boton onClick={() => setNota(null)}>{t.cancelar}</Boton>
              </div>
            </form>
          )}
          {seguro}
          {falla}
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
              {boton(t.repetir, () => puente.repetirCorrida(c.id))}
              <Mas etiqueta={`${textos.menus.mas}: ${visible(c.titulo)}`} grupos={[[c.hilo !== null && { id: "saltar", nombre: t.saltar, alElegir: () => void hacer(() => puente.saltarPaso(c.id)) }, abrir, dejar]]} />
            </>
          }
        >
          {e.dato.tipo === "Comando" && e.dato.dato.salida && <pre className="comando corrida-salida">{visible(e.dato.dato.salida)}</pre>}
          {seguro}
          {falla}
        </AvisoEstado>
      )}
    </>
  );
}
