import { Archive, Download, History } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import type { Respaldo, VersionNueva } from "../../contratos";
import { explicar, explicarActualizar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Mas } from "../../ui/Mas";
import { Pantalla } from "../../ui/Pantalla";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import type { DeAjustes } from "./Ajustes";

const t = textos.respaldos;
const v = textos.actualizaciones;

const medianoche = (cuando: number) => new Date(cuando).setHours(0, 0, 0, 0);
/** Días de calendario, no de 24 horas: uno de anoche es de ayer. */
const diasDesde = (cuando: number) => Math.round((medianoche(Date.now()) - medianoche(cuando)) / 86_400_000);

function dicho(cuando: number) {
  const hora = new Date(cuando).toLocaleTimeString("es-MX", { hour: "numeric", minute: "2-digit", hourCycle: "h23" });
  const dias = diasDesde(cuando);
  if (dias < 2) return `${dias === 1 ? t.ayer : t.hoy}, ${hora}`;
  return `${new Date(cuando).toLocaleDateString("es-MX", { day: "numeric", month: "long" })}, ${hora}`;
}

type Props = DeAjustes & { version: VersionNueva | null; alEncontrar: (version: VersionNueva | null) => void; alVerVersion: () => void };

/** Las copias de la base en este equipo, cómo volver a una, y qué versión de Malacate es esta. */
export function Datos({ puente, marco, valor, guardar, error: noSeGuardo, version, alEncontrar, alVerVersion }: Props) {
  const [lista, setLista] = useState<Respaldo[] | null>(null);
  const [pregunta, setPregunta] = useState<{ uno: Respaldo; que: "volver" | "borrar" } | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [aviso, setAviso] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    puente.respaldos().then(
      (r) => vivo && setLista(r),
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente]);

  async function hacer(que: () => Promise<unknown>, listo?: string) {
    setOcupado(true);
    setError(null);
    setAviso(null);
    setPregunta(null);
    try {
      if ((await que()) !== false && listo) setAviso(listo);
      setLista(await puente.respaldos());
    } catch (e) {
      setError(explicar(e));
    } finally {
      setOcupado(false);
    }
  }

  const dias = lista?.[0] ? diasDesde(lista[0].cuando) : null;
  return (
    <Pantalla
      {...marco}
      dato={lista === null ? t.titulo : dias === null ? t.ninguno : t.hace(dias)}
      detalle={dias !== null && dias > 2 ? t.viejo : t.detalle}
      acciones={
        <Boton variante="principal" disabled={ocupado} onClick={() => void hacer(() => puente.respaldar())}>
          <Archive size={16} aria-hidden="true" /> {ocupado ? t.haciendo : t.ahora}
        </Boton>
      }
    >
      <div className="lado-a-lado datos">
        <Tarjeta titulo={t.titulo}>
          {error && <p role="alert">{error}</p>}
          {aviso && <p role="status">{aviso}</p>}
          {lista?.length === 0 && <p className="apoyo">{t.vacio}</p>}
          <ul className="lista">
            {(lista ?? []).map((r) => {
              const cual = dicho(r.cuando);
              const suya = pregunta?.uno.nombre === r.nombre ? pregunta.que : null;
              return (
                <li key={r.nombre}>
                  <Renglon
                    icono={
                      <span className="icono">
                        <History size={16} aria-hidden="true" />
                      </span>
                    }
                    nombre={cual}
                    detalle={`${t.clases[r.clase]}, ${t.mb((r.tamano / 1e6).toLocaleString("es-MX", { maximumFractionDigits: 1 }))}`}
                  >
                    <Boton disabled={ocupado} aria-label={t.de(t.volver, cual)} onClick={() => setPregunta({ uno: r, que: "volver" })}>
                      {t.volver}
                    </Boton>
                    <Mas
                      etiqueta={t.de(textos.menus.mas, cual)}
                      grupos={[
                        [
                          { id: "guardar", nombre: t.guardar, apagada: ocupado, alElegir: () => void hacer(() => puente.guardarRespaldoEn(r.nombre), t.guardado) },
                          { id: "borrar", nombre: t.borrar, apagada: ocupado, alElegir: () => setPregunta({ uno: r, que: "borrar" }) },
                        ],
                      ]}
                    />
                  </Renglon>
                  {suya && (
                    <div role="alertdialog" className="casilla pregunta-seguro" aria-label={suya === "volver" ? t.pregunta(cual) : t.preguntaBorrar(cual)}>
                      <strong>{suya === "volver" ? t.pregunta(cual) : t.preguntaBorrar(cual)}</strong>
                      <p>{suya === "volver" ? t.preguntaDetalle : t.borrarDetalle}</p>
                      <div>
                        <Boton variante="grana" onClick={() => void hacer(() => (suya === "volver" ? puente.volverARespaldo(r.nombre) : puente.borrarRespaldo(r.nombre)))}>
                          {suya === "volver" ? t.si : t.borrarSi}
                        </Boton>
                        <Boton autoFocus onClick={() => setPregunta(null)}>
                          {t.no}
                        </Boton>
                      </div>
                    </div>
                  )}
                </li>
              );
            })}
          </ul>
          <p className="apoyo datos-nota">{t.nota}</p>
        </Tarjeta>
        <Version puente={puente} github={valor.github} version={version} alEncontrar={alEncontrar} alVer={alVerVersion}>
          <hr className="linea" />
          <Renglon nombre={v.sola} detalle={v.solaDetalle}>
            <Interruptor etiqueta={v.sola} encendido={valor.buscar_versiones} alCambiar={() => guardar({ buscar_versiones: !valor.buscar_versiones })} />
          </Renglon>
          {noSeGuardo && <p role="alert">{noSeGuardo}</p>}
          <p className="apoyo datos-nota">{v.creditos}</p>
        </Version>
      </div>
    </Pantalla>
  );
}

/** La instalada, y buscar otra a mano. */
function Version({ puente, github, version, alEncontrar, alVer, children }: { puente: DeAjustes["puente"]; github: boolean; version: VersionNueva | null; alEncontrar: Props["alEncontrar"]; alVer: () => void; children: ReactNode }) {
  const [instalada, setInstalada] = useState<string | null>(null);
  const [buscando, setBuscando] = useState(false);
  const [alDia, setAlDia] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    puente.versionInstalada().then(
      (cual) => vivo && setInstalada(cual),
      (e) => vivo && setError(explicarActualizar(e)),
    );
    return () => void (vivo = false);
  }, [puente]);

  async function buscar() {
    setBuscando(true);
    setError(null);
    setAlDia(false);
    try {
      const nueva = await puente.buscarVersion();
      setAlDia(nueva === null);
      alEncontrar(nueva);
    } catch (e) {
      setError(explicarActualizar(e));
    } finally {
      setBuscando(false);
    }
  }

  return (
    <Tarjeta titulo={version ? v.lista(version.version) : instalada ? textos.barra.version(instalada) : v.version} nota={version && instalada ? v.tienes(instalada) : undefined}>
      <p>{version ? v.reabre : !github ? v.sinGitHub : alDia ? <span role="status">{v.alDia}</span> : v.detalle}</p>
      <div className="datos-boton">
        {version ? (
          <Boton variante="principal" onClick={alVer}>
            <Download size={16} aria-hidden="true" /> {v.ver}
          </Boton>
        ) : (
          <Boton disabled={buscando || !github} onClick={() => void buscar()}>
            {buscando ? v.buscando : v.buscar}
          </Boton>
        )}
      </div>
      {error && <p role="alert">{error}</p>}
      {children}
    </Tarjeta>
  );
}
