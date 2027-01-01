import { useState } from "react";
import type { ArchivoDeIa, Ia, Lector, Manda, Propuesta, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hace } from "../../ui/hora";
import { Interruptor } from "../../ui/Interruptor";
import { Menu } from "../../ui/Menu";
import { Radios, Renglon, Tarjeta } from "../../ui/Tarjeta";
import { motivo, type ArchivosLeidos } from "./useArchivosDeIa";
import "./instrucciones.css";

const t = textos.instrucciones;
const MANDAN = (["Archivos", "Encendido"] as const).map((id) => ({ id, nombre: t.mandan[id].titulo, detalle: t.mandan[id].detalle }));

export const tituloDe = ({ que }: Propuesta) => visible(que.tipo === "Agente" ? que.dato.nombre : que.tipo === "Permiso" ? que.dato.comando : que.dato.texto);

/** De dónde sale y qué es: «Regla de CLAUDE.md, con freno». */
export const queRegla = (p: Propuesta) => `${t.de[p.que.tipo](visible(p.archivo))}${p.que.tipo === "Bloqueo" && p.que.dato.freno ? `, ${t.freno}` : ""}`;

const donde = (proyecto: Proyecto, repositorio: string, ruta: string) => visible(proyecto.otros.length ? `${repositorio.split(/[\\/]/).at(-1)}/${ruta}` : ruta);
const juntar = (nombres: string[]) => new Intl.ListFormat("es", { type: "conjunction" }).format(nombres);

/** Lo que se hace con ellos, una cosa a la vez. */
export function useAcciones(puente: Puente, proyecto: Proyecto, { releer }: ArchivosLeidos, alCambiarAgentes: () => void) {
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);

  async function pedir(accion: () => Promise<unknown>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await accion();
    } catch (e) {
      setError(motivo(e));
    }
    await releer();
    setOcupado(false);
  }

  return {
    error,
    ocupado,
    interpretar: (con: Ia) =>
      pedir(() => {
        const acaba = puente.interpretarArchivos(proyecto.id, con);
        // Para enseñar que ya empezó.
        void releer();
        return acaba;
      }),
    noInterpretar: (no: boolean) => pedir(() => puente.noInterpretar(proyecto.id, no)),
    mandar: (cual: Manda) => pedir(() => puente.mandarArchivos(proyecto.id, cual)),
    detener: () => void puente.detenerInterpretar(proyecto.id).catch(() => {}),
    /** Las que fallan no detienen a las demás. */
    encender: (cuales: Propuesta[], encendida: boolean) =>
      pedir(async () => {
        let fallo: unknown = null;
        for (const { id } of cuales) await puente.encenderPropuesta(id, encendida).catch((e) => (fallo = e));
        if (cuales.some((p) => p.que.tipo === "Agente")) alCambiarAgentes();
        if (fallo) throw fallo;
      }),
  };
}

export type Acciones = ReturnType<typeof useAcciones>;

type DeArchivos = { proyecto: Proyecto; leido: ArchivosLeidos; acciones: Acciones };

/** Si los interpreta una IA, con cuál y cuánto gasta. */
export function PreguntaDeArchivos({ leido: { datos }, acciones, ias }: Omit<DeArchivos, "proyecto"> & { ias: Ia[] }) {
  const [elegida, setElegida] = useState<Ia | null>(null);
  const ia = elegida && ias.includes(elegida) ? elegida : ias[0];
  if (!datos) return null;
  if (datos.en_marcha)
    return (
      <Tarjeta className={`obra ia-${datos.en_marcha}`} role="status" pie={<Boton onClick={acciones.detener}>{t.detener}</Boton>}>
        <p>
          <span className="punto" aria-hidden="true" /> {t.leyendo(textos.ias[datos.en_marcha])}
        </p>
      </Tarjeta>
    );
  if (!datos.por_interpretar.length || datos.dijo_no) return null;
  return (
    <Tarjeta
      vidrio="denso"
      titulo={t.pregunta(datos.por_interpretar.length)}
      nota={datos.por_interpretar.map(visible).join(", ")}
      aria-label={t.pregunta(datos.por_interpretar.length)}
      pie={
        ia && (
          <>
            <Boton variante="principal" aria-disabled={acciones.ocupado} onClick={() => void acciones.interpretar(ia)}>
              {t.si}
            </Boton>
            <Boton aria-disabled={acciones.ocupado} onClick={() => void acciones.noInterpretar(true)}>
              {t.no}
            </Boton>
            <Menu etiqueta={t.conCual} valor={ia} opciones={ias.map((id) => ({ id, nombre: textos.ias[id], ia: id }))} alElegir={(id) => setElegida(id as Ia)} />
          </>
        )
      }
    >
      <p>{t.promesa}</p>
      <p className="apoyo">{ia ? t.gasto(datos.tokens) : t.sinIa}</p>
      {acciones.error && <p role="alert">{acciones.error}</p>}
    </Tarjeta>
  );
}

/** Una regla, un permiso o un agente que dice un archivo. Se usa con `key` de cuál. */
export function DetalleRegla({ proyecto, leido, acciones, propuesta: p }: DeArchivos & { propuesta: Propuesta }) {
  const titulo = tituloDe(p);
  const texto = p.que.tipo === "Instruccion" || p.que.tipo === "Bloqueo";
  // Quiénes leen el archivo por su cuenta: para ellas, apagarla aquí no cambia nada.
  const lectores = leido.datos?.archivos.find((a) => a.repositorio === p.repositorio && a.ruta === p.archivo)?.lectores ?? [];
  const igual = texto && !p.encendida ? lectores.filter((l) => l.carga !== "No").map((l) => textos.ias[l.ia]) : [];
  return (
    <Tarjeta vidrio="denso" className="recorre" titulo={t.grupos[p.que.tipo].titulo} nota={t.dondeLoDice(donde(proyecto, p.repositorio, p.archivo))}>
      {p.que.tipo === "Permiso" ? <code className="comando">{titulo}</code> : <p className="contexto-texto">{titulo}</p>}
      <Renglon nombre={t.encendida} detalle={t.grupos[p.que.tipo].detalle}>
        <Interruptor etiqueta={titulo} encendido={p.encendida} disabled={acciones.ocupado} alCambiar={() => void acciones.encender([p], !p.encendida)} />
      </Renglon>
      {p.que.tipo === "Bloqueo" && <p className="apoyo">{p.que.dato.freno ? t.conFreno(visible(p.que.dato.freno)) : t.soloTexto}</p>}
      {p.que.tipo === "Agente" && <p className="apoyo">{t.hasta(textos.modos[p.que.dato.modo].nombre)}</p>}
      {igual.length > 0 && <p className="apoyo">{(igual.length === 1 ? t.igualLaLee : t.igualLaLeen)(juntar(igual), donde(proyecto, p.repositorio, p.archivo))}</p>}
      {p.vieja && <p role="alert">{t.vieja}</p>}
      {(p.cita || p.que.tipo === "Agente") && (
        <details>
          <summary>{t.talCual}</summary>
          <pre className="comando">{visible(p.que.tipo === "Agente" ? p.que.dato.instrucciones : p.cita)}</pre>
        </details>
      )}
      {acciones.error && <p role="alert">{acciones.error}</p>}
    </Tarjeta>
  );
}

/** Si vale el archivo entero o solo lo encendido. */
export function QuienManda({ proyecto, leido: { datos }, acciones, alCerrar }: DeArchivos & { alCerrar: () => void }) {
  if (!datos) return null;
  /** Las que cargan sus archivos diga lo que diga Malacate. */
  const sinRemedio = proyecto.reglas.ias.filter((x) => x === "Copilot" || x === "Antigravity").map((x) => textos.ias[x]);
  const enciendeAlgo = datos.propuestas.some((p) => p.encendida && (p.que.tipo === "Instruccion" || p.que.tipo === "Bloqueo"));
  return (
    <Tarjeta vidrio="denso" className="recorre" titulo={t.manda} pie={<Boton onClick={alCerrar}>{t.cerrar}</Boton>}>
      <Radios etiqueta={t.manda} nombre="manda" valor={datos.manda} opciones={MANDAN} disabled={acciones.ocupado} alElegir={(cual) => void acciones.mandar(cual)} />
      {datos.manda === "Encendido" && !enciendeAlgo && <p role="status">{t.nadaEncendido}</p>}
      {datos.manda === "Encendido" && sinRemedio.length > 0 && <p className="apoyo">{t.menos(juntar(sinRemedio), sinRemedio.length)}</p>}
      <details>
        <summary>{t.chocan}</summary>
        <dl className="archivos-ia-ganan">
          {t.ganan.map(([que, quien]) => (
            <div key={que}>
              <dt>{que}</dt>
              <dd className="apoyo">{quien}</dd>
            </div>
          ))}
        </dl>
      </details>
      {acciones.error && <p role="alert">{acciones.error}</p>}
    </Tarjeta>
  );
}

/** Qué archivos hay, cuántas veces los lee cada IA y lo demás que trae el proyecto. */
export function Lecturas({ proyecto, leido: { datos }, ahora, alCerrar }: Omit<DeArchivos, "acciones"> & { ahora: number; alCerrar: () => void }) {
  if (!datos) return null;
  const conLectores = datos.archivos.filter((a) => a.lectores.length);
  const demas = datos.archivos.filter((a) => !a.lectores.length);
  return (
    <Tarjeta vidrio="denso" className="recorre" titulo={t.titulo} nota={t.detalle} pie={<Boton onClick={alCerrar}>{t.cerrar}</Boton>}>
      {!datos.archivos.length && <p>{t.ninguno}</p>}
      {conLectores.map((a) => (
        <Leido key={`${a.repositorio} ${a.ruta}`} archivo={a} nombre={donde(proyecto, a.repositorio, a.ruta)} ahora={ahora} />
      ))}
      {conLectores.length > 0 && (
        <p className="apoyo">
          {t.lecturasDetalle} {t.noSeCuenta}
        </p>
      )}
      {demas.length > 0 && (
        <section aria-label={t.demas}>
          <h3>{t.demas}</h3>
          <ul className="lista">
            {demas.map((a) => (
              <li key={`${a.repositorio} ${a.ruta}`}>
                <Renglon nombre={<code>{donde(proyecto, a.repositorio, a.ruta)}</code>} detalle={t.clases[a.clase]} />
              </li>
            ))}
          </ul>
        </section>
      )}
    </Tarjeta>
  );
}

function Leido({ archivo, nombre, ahora }: { archivo: ArchivoDeIa; nombre: string; ahora: number }) {
  const estado = t.estados[archivo.estado];
  return (
    <section aria-label={nombre} className="archivos-ia-leido">
      <h3>
        <code>{nombre}</code>
      </h3>
      {estado && <p className="apoyo">{estado}</p>}
      <ul className="lista">
        {archivo.lectores.map((l) => (
          <li key={l.ia} className={`ia-${l.ia}`}>
            <Renglon
              nombre={
                <>
                  <span className="punto" aria-hidden="true" /> {textos.ias[l.ia]}
                </>
              }
              detalle={t.carga[l.carga]}
            >
              <small className="archivos-ia-cuentas">{[...cuentas(l), l.ultima !== null && t.ultima(hace(l.ultima, ahora))].filter(Boolean).join(". ")}</small>
            </Renglon>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** Lo que no se sabe no es cero. */
function cuentas({ carga, solas, abiertas, entregadas }: Lector): string[] {
  const si = [solas === null && carga !== "No" && t.noInforma, solas && t.solas(solas), abiertas && t.abiertas(abiertas), entregadas && t.entregadas(entregadas)].filter((x) => typeof x === "string");
  return si.length ? si : [t.nunca];
}
