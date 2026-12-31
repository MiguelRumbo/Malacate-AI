import { useState } from "react";
import type { ArchivoDeIa, Ia, Lector, Propuesta, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hace } from "../../ui/hora";
import { Interruptor } from "../../ui/Interruptor";
import { Menu } from "../../ui/Menu";
import { motivo, type ArchivosLeidos } from "./useArchivosDeIa";
import "./instrucciones.css";

const t = textos.instrucciones;
const GRUPOS = ["Instruccion", "Bloqueo", "Permiso", "Agente"] as const;

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  leido: ArchivosLeidos;
  /** Las que pueden interpretarlos ahora. La primera es la sugerida. */
  ias: Ia[];
  ahora: number;
  alCambiarAgentes: () => void;
};

const titulo = ({ que }: Propuesta) => visible(que.tipo === "Agente" ? que.dato.nombre : que.tipo === "Permiso" ? que.dato.comando : que.dato.texto);

/** Se usa con `key` del proyecto. */
export function ArchivosDeIa({ puente, proyecto, leido, ias, ahora, alCambiarAgentes }: Props) {
  const { datos, releer } = leido;
  const [elegida, setElegida] = useState<Ia | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const ia = elegida && ias.includes(elegida) ? elegida : ias[0];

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

  const interpretar = (con: Ia) =>
    pedir(() => {
      const acaba = puente.interpretarArchivos(proyecto.id, con);
      // Para enseñar que ya empezó.
      void releer();
      return acaba;
    });

  /** Las que fallan no detienen a las demás. */
  const encender = (cuales: Propuesta[], encendida: boolean) =>
    pedir(async () => {
      let fallo: unknown = null;
      for (const { id } of cuales) await puente.encenderPropuesta(id, encendida).catch((e) => (fallo = e));
      if (cuales.some((p) => p.que.tipo === "Agente")) alCambiarAgentes();
      if (fallo) throw fallo;
    });

  if (!datos) return <section className="archivos-ia">{leido.error ? <p role="alert">{leido.error}</p> : <p>{t.cargando}</p>}</section>;

  const { archivos, propuestas, por_interpretar: faltan, tokens, dijo_no, en_marcha } = datos;
  const donde = (repositorio: string, ruta: string) => visible(proyecto.otros.length ? `${repositorio.split(/[\\/]/).at(-1)}/${ruta}` : ruta);
  const conLectores = archivos.filter((a) => a.lectores.length);
  const demas = archivos.filter((a) => !a.lectores.length);

  const pregunta = en_marcha ? (
    <div className="archivos-ia-pregunta" role="status">
      <p className={`ia-${en_marcha}`}>
        <span className="punto" aria-hidden="true" /> {t.leyendo(textos.ias[en_marcha])}
      </p>
      <Boton onClick={() => void puente.detenerInterpretar(proyecto.id).catch(() => {})}>{t.detener}</Boton>
    </div>
  ) : !faltan.length ? null : dijo_no ? (
    <div className="archivos-ia-pregunta archivos-ia-no">
      <p>{t.dijoNo}</p>
      <Boton aria-disabled={ocupado} onClick={() => void pedir(() => puente.noInterpretar(proyecto.id, false))}>
        {t.siempreSi}
      </Boton>
    </div>
  ) : (
    <section className="archivos-ia-pregunta" aria-labelledby="archivos-ia-pregunta">
      <h2 id="archivos-ia-pregunta">{t.pregunta(faltan.length)}</h2>
      <p>{t.gasto(tokens)}</p>
      <p>{t.promesa}</p>
      <p className="archivos-ia-cuales">
        {faltan.map((ruta) => (
          <code key={ruta}>{visible(ruta)}</code>
        ))}
      </p>
      {ia ? (
        <div className="archivos-ia-botones">
          <Boton variante="principal" aria-disabled={ocupado} onClick={() => void interpretar(ia)}>
            {t.si}
          </Boton>
          <Boton aria-disabled={ocupado} onClick={() => void pedir(() => puente.noInterpretar(proyecto.id, true))}>
            {t.no}
          </Boton>
          <Menu etiqueta={t.conCual} valor={ia} opciones={ias.map((id) => ({ id, nombre: textos.ias[id], ia: id }))} alElegir={(id) => setElegida(id as Ia)} />
        </div>
      ) : (
        <p>{t.sinIa}</p>
      )}
    </section>
  );

  const juntar = (nombres: string[]) => new Intl.ListFormat("es", { type: "conjunction" }).format(nombres);
  /** Las que cargan sus archivos diga lo que diga Malacate. */
  const sinRemedio = proyecto.reglas.ias.filter((x) => x === "Copilot" || x === "Antigravity").map((x) => textos.ias[x]);
  const enciendeAlgo = propuestas.some((p) => p.encendida && (p.que.tipo === "Instruccion" || p.que.tipo === "Bloqueo"));
  const mando = conLectores.length > 0 && (
    <fieldset className="archivos-ia-mando">
      <legend>{t.manda}</legend>
      {(["Archivos", "Encendido"] as const).map((uno) => (
        <label key={uno}>
          <input type="radio" name="manda" checked={datos.manda === uno} disabled={ocupado} onChange={() => void pedir(() => puente.mandarArchivos(proyecto.id, uno))} />
          <span>
            <strong>{t.mandan[uno].titulo}</strong>
            <small>{t.mandan[uno].detalle}</small>
          </span>
        </label>
      ))}
      {datos.manda === "Encendido" && !enciendeAlgo && <p role="status">{t.nadaEncendido}</p>}
      {datos.manda === "Encendido" && sinRemedio.length > 0 && <p>{t.menos(juntar(sinRemedio), sinRemedio.length)}</p>}
      <details>
        <summary>{t.chocan}</summary>
        <dl>
          {t.ganan.map(([que, quien]) => (
            <div key={que}>
              <dt>{que}</dt>
              <dd>{quien}</dd>
            </div>
          ))}
        </dl>
      </details>
    </fieldset>
  );

  /** Quiénes leen el archivo por su cuenta: para ellas, apagarla aquí no cambia nada. */
  const igual = (p: Propuesta) => {
    if (p.encendida || (p.que.tipo !== "Instruccion" && p.que.tipo !== "Bloqueo")) return null;
    const lectores = archivos.find((a) => a.repositorio === p.repositorio && a.ruta === p.archivo)?.lectores ?? [];
    const ias = lectores.filter((l) => l.carga !== "No").map((l) => textos.ias[l.ia]);
    if (!ias.length) return null;
    return (ias.length === 1 ? t.igualLaLee : t.igualLaLeen)(juntar(ias), donde(p.repositorio, p.archivo));
  };

  const fila = (p: Propuesta) => (
    <li key={p.id}>
      <div>
        {p.que.tipo === "Permiso" ? <code>{titulo(p)}</code> : <strong>{titulo(p)}</strong>}
        {p.que.tipo === "Bloqueo" && <small>{p.que.dato.freno ? t.conFreno(visible(p.que.dato.freno)) : t.soloTexto}</small>}
        {p.que.tipo === "Agente" && <small>{t.hasta(textos.modos[p.que.dato.modo].nombre)}</small>}
        {igual(p) && <small className="archivos-ia-igual">{igual(p)}</small>}
        {p.vieja && <small className="archivos-ia-vieja">{t.vieja}</small>}
        <details>
          <summary>{t.dondeLoDice(donde(p.repositorio, p.archivo))}</summary>
          <pre>{visible(p.que.tipo === "Agente" ? p.que.dato.instrucciones : p.cita)}</pre>
        </details>
      </div>
      <Interruptor etiqueta={titulo(p)} encendido={p.encendida} disabled={ocupado} alCambiar={() => void encender([p], !p.encendida)} />
    </li>
  );

  return (
    <section className="archivos-ia" aria-label={t.titulo}>
      <header>
        <h1>{t.titulo}</h1>
        <p>{t.detalle}</p>
      </header>
      {(error || leido.error) && <p role="alert">{error ?? leido.error}</p>}
      {!archivos.length && <p>{t.ninguno}</p>}
      {pregunta}
      {mando}
      {GRUPOS.map((grupo) => {
        const suyas = propuestas.filter((p) => p.que.tipo === grupo);
        const apagadas = suyas.filter((p) => !p.encendida && !p.vieja);
        if (!suyas.length) return null;
        return (
          <section key={grupo} aria-label={t.grupos[grupo].titulo}>
            <header className="archivos-ia-grupo">
              <h2>{t.grupos[grupo].titulo}</h2>
              {/* Los permisos se miran uno por uno. */}
              {grupo !== "Permiso" && apagadas.length > 1 && (
                <Boton aria-disabled={ocupado} onClick={() => void encender(apagadas, true)}>
                  {t.todas(apagadas.length)}
                </Boton>
              )}
            </header>
            <p>{t.grupos[grupo].detalle}</p>
            <ul>{suyas.map(fila)}</ul>
          </section>
        );
      })}
      {conLectores.length > 0 && (
        <section aria-label={t.lecturas}>
          <h2>{t.lecturas}</h2>
          <p>{t.lecturasDetalle}</p>
          <div className="archivos-ia-tabla">
            <table>
              <thead>
                <tr>
                  <th scope="col">{t.archivo}</th>
                  {conLectores[0]!.lectores.map((l) => (
                    <th key={l.ia} scope="col" className={`ia-${l.ia}`}>
                      <span className="punto" aria-hidden="true" /> {textos.ias[l.ia]}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {conLectores.map((a) => (
                  <Fila key={`${a.repositorio} ${a.ruta}`} archivo={a} nombre={donde(a.repositorio, a.ruta)} ahora={ahora} />
                ))}
              </tbody>
            </table>
          </div>
          <p>{t.noSeCuenta}</p>
        </section>
      )}
      {demas.length > 0 && (
        <section aria-label={t.demas}>
          <h2>{t.demas}</h2>
          <ul className="archivos-ia-demas">
            {demas.map((a) => (
              <li key={`${a.repositorio} ${a.ruta}`}>
                <code>{donde(a.repositorio, a.ruta)}</code>
                <small>{t.clases[a.clase]}</small>
              </li>
            ))}
          </ul>
        </section>
      )}
    </section>
  );
}

function Fila({ archivo, nombre, ahora }: { archivo: ArchivoDeIa; nombre: string; ahora: number }) {
  const estado = t.estados[archivo.estado];
  return (
    <tr>
      <th scope="row">
        <code>{nombre}</code>
        {estado && <small>{estado}</small>}
        {archivo.lectores.every((l) => l.carga === "No") && <small>{t.nadie}</small>}
      </th>
      {archivo.lectores.map((l) => (
        <td key={l.ia}>
          <span>{t.carga[l.carga]}</span>
          {cuentas(l).map((c) => (
            <small key={c}>{c}</small>
          ))}
          {l.ultima !== null && <small>{t.ultima(hace(l.ultima, ahora))}</small>}
        </td>
      ))}
    </tr>
  );
}

/** Lo que no se sabe no es cero. */
function cuentas({ carga, solas, abiertas, entregadas }: Lector): string[] {
  const si = [solas === null && carga !== "No" && t.noInforma, solas && t.solas(solas), abiertas && t.abiertas(abiertas), entregadas && t.entregadas(entregadas)].filter((x) => typeof x === "string");
  return si.length ? si : [t.nunca];
}
