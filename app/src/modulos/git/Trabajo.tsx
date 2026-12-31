import { Fragment, useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import type { Copia, EnMapa, Hilo, Mapa as DatosDelMapa, Proyecto, Solicitud } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hora } from "../../ui/hora";
import { marcaDe } from "../../ui/estados";
import { Mapa, queUne } from "./Mapa";
import "./git.css";

const t = textos.trabajo;

export const esPrincipal = (h: Hilo) => h.copia === null && h.padre === null;

export const nombreHilo = (h: Hilo) => visible(h.titulo ?? nombreCopia({ carpeta: h.copia ?? "" }));

/** Trabajo que se perdería o se olvidaría: archivos sin guardar o commits que el proyecto no tiene. */
export const aMedias = ({ estado }: Copia) => estado.tipo === "Sana" && (estado.dato.cambios > 0 || !!estado.dato.adelante);

export const nombreCopia = ({ carpeta, rama }: { carpeta: string; rama?: string | null }) => rama ?? carpeta.split(/[\\/]/).at(-1)!;

function situacion({ estado }: Copia): string {
  if (estado.tipo !== "Sana") return estado.tipo === "Ilegible" ? `${t.Ilegible} ${visible(estado.dato)}` : t[estado.tipo];
  const { cambios, adelante } = estado.dato;
  const partes = [cambios > 0 && t.cambios(cambios), !!adelante && t.adelante(adelante), adelante === null && t.sinComparar];
  return partes.filter(Boolean).join(". ") || t.limpia;
}

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  /** Los del proyecto, con su estado de ahora. */
  hilos: Hilo[];
  alAbrir: (hilo: Hilo, nuevo: boolean) => void;
  alCrear: () => void;
  /** El de un ayudante dice de quién es. */
  nombreDe: (hilo: Hilo) => string;
  alVer: (hilo: Hilo) => void;
  /** Abre el hilo con sus cambios al lado. */
  alVerCambios: (hilo: Hilo) => void;
  pideDe: (hilo: number) => Solicitud | undefined;
  ahora: number;
  /** Las carpetas del proyecto. */
  repositorios: ReactNode;
  /** Las conversaciones de fuera de Malacate. */
  traer: ReactNode;
  /** Lo que se puede hacer con un hilo. `alHecho`: algo cambió. */
  acciones: (hilo: Hilo, nombre: string, alHecho: () => void) => ReactNode;
};

/** Se usa con `key` del proyecto. */
export function Trabajo({ puente, proyecto, hilos, alAbrir, alCrear, nombreDe, alVer, alVerCambios, pideDe, ahora, repositorios, traer, acciones }: Props) {
  const [copias, setCopias] = useState<Copia[] | null>(null);
  const [mapa, setMapa] = useState<DatosDelMapa[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const lista = useRef<HTMLUListElement>(null);
  const [ocupado, setOcupado] = useState(false);

  const leer = useCallback(() => {
    setError(null);
    puente.copias(proyecto.id).then(setCopias, (e) => setError(typeof e === "string" ? visible(e) : explicar(e)));
    // Comparar tarda más que listar: la lista no lo espera, y sin mapa sigue sirviendo.
    puente.mapa(proyecto.id).then(setMapa, () => setMapa(null));
  }, [puente, proyecto.id]);
  useEffect(leer, [leer, proyecto.otros.length]);

  async function retomar(copia: Copia) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      const hilo = await puente.retomarCopia(proyecto.id, copia.carpeta);
      alAbrir(hilo, !hilos.some((h) => h.id === hilo.id));
    } catch (e) {
      leer();
      setError(explicar(e));
    }
    setOcupado(false);
  }

  const enMapa = useMemo(() => new Map(mapa?.flatMap((m) => m.trabajos).map((m) => [m.carpeta, m])), [mapa]);
  const dibujar = (trabajos: EnMapa[]) => trabajos.map((m) => {
    const hilo = hilos.find((h) => h.id === m.hilo);
    const estado = hilo ? marcaDe(hilo, pideDe(hilo.id)) : { marca: "quieto" as const, texto: m.copia.tipo === "Sana" ? textos.estados.nuevo : t[m.copia.tipo] };
    return { ...m, ...estado, nombre: hilo ? nombreDe(hilo) : visible(nombreCopia(m)) };
  });

  function irA(carpeta: string) {
    const suya = [...(lista.current?.children ?? [])].find((li) => (li as HTMLElement).dataset.carpeta === carpeta);
    suya?.scrollIntoView?.({ block: "center" });
    suya?.querySelector<HTMLElement>("details")?.setAttribute("open", "");
    suya?.querySelector("button")?.focus();
  }

  const papelera = hilos.filter((h) => h.situacion === "EnPapelera");
  const orden = copias && [...copias].sort((a, b) => Number(aMedias(b)) - Number(aMedias(a)));
  return (
    <div className="trabajo">
      <h1>{t.titulo}</h1>
      <p>{t.detalle}</p>
      <div>
        <Boton onClick={alCrear}>{textos.abrirHilo.abrir}</Boton>
      </div>
      {traer}
      {repositorios}
      {error && (
        <div className="trabajo-error" role="alert">
          {error} <Boton onClick={leer}>{textos.fallo.reintentar}</Boton>
        </div>
      )}
      {mapa?.map((m) => (
        <Fragment key={m.repositorio}>
          {mapa.length > 1 && m.trabajos.length > 0 && <h2>{visible(m.repositorio.split(/[\\/]/).at(-1)!)}</h2>}
          <Mapa datos={m} trabajos={dibujar(m.trabajos)} ahora={ahora} alElegir={irA} />
        </Fragment>
      ))}
      {!copias && !error && <p>{t.buscando}</p>}
      {orden?.length === 0 && <p>{t.vacio}</p>}
      <ul ref={lista}>
        {orden?.map((copia) => {
          // Un ayudante en Plan comparte la carpeta de quien lo pidió: esa copia es de él.
          const suyos = hilos.filter((h) => h.copia === copia.carpeta);
          const hilo = suyos.find((h) => h.padre === null);
          const ayudante = hilo ? undefined : suyos[0];
          const nombre = ayudante ? nombreDe(ayudante) : hilo ? nombreHilo({ ...hilo, titulo: hilo.titulo ?? nombreCopia(copia) }) : visible(nombreCopia(copia));
          return (
            <li key={copia.carpeta} data-carpeta={copia.carpeta}>
              <div>
                <strong>{nombre}</strong>
                {hilo && (hilo.situacion === "Terminado" || hilo.situacion === "Archivado") && <span>{t.situacion[hilo.situacion]}</span>}
                <span className={aMedias(copia) || copia.estado.tipo !== "Sana" ? "a-medias" : undefined}>{situacion(copia)}</span>
                {copia.estado.tipo === "Sana" && enMapa.has(copia.carpeta) && <span>{queUne(enMapa.get(copia.carpeta)!)}</span>}
                <small>
                  {copia.movida !== null && `${t.movida(hora(copia.movida / 1000))} · `}
                  {hilo && <code title={`${t.enSuCopia}: ${visible(copia.carpeta)}`}>{visible(copia.rama ?? textos.entorno.sinRama)}</code>}
                </small>
                {hilo && (
                  <details>
                    <summary>{textos.acciones.ver}</summary>
                    {copia.estado.tipo === "Sana" && (
                      <Boton aria-label={`${textos.mapa.cambios}: ${nombre}`} onClick={() => alVerCambios(hilo)}>
                        {textos.mapa.cambios}
                      </Boton>
                    )}
                    {acciones(hilo, nombre, leer)}
                  </details>
                )}
              </div>
              {ayudante ? (
                <Boton aria-label={`${t.abrir}: ${nombre}`} onClick={() => alVer(ayudante)}>
                  {t.abrir}
                </Boton>
              ) : copia.estado.tipo === "Sana" && (
                <Boton
                  variante={aMedias(copia) ? "principal" : "secundario"}
                  aria-label={`${hilo ? t.abrir : t.retomar}: ${nombre}`}
                  aria-disabled={ocupado}
                  onClick={() => void retomar(copia)}
                >
                  {hilo ? t.abrir : t.retomar}
                </Boton>
              )}
            </li>
          );
        })}
      </ul>
      {!!orden?.length && <p className="trabajo-nota">{t.aviso}</p>}
      {papelera.length > 0 && (
        <section aria-label={t.papelera}>
          <h2>{t.papelera}</h2>
          <p>{t.papeleraDetalle}</p>
          <ul>
            {papelera.map((h) => (
              <li key={h.id}>
                <div>
                  <strong>{nombreDe(h)}</strong>
                  {acciones(h, nombreDe(h), leer)}
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}
