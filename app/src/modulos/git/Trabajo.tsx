import { FolderGit2, Import, Layers } from "lucide-react";
import { useCallback, useEffect, useMemo, useState, type ReactNode } from "react";
import type { Copia, EnMapa, Hilo, Mapa as DatosDelMapa, Proyecto, Solicitud } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Mas } from "../../ui/Mas";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Tarjeta } from "../../ui/Tarjeta";
import { enMarcha, marcaDe } from "../../ui/estados";
import { Copias } from "./Copias";
import { Mapa } from "./Mapa";
import { nombreCopia } from "./nombres";
import "./git.css";

export { aMedias, esPrincipal, nombreCopia, nombreHilo } from "./nombres";

const t = textos.trabajo;

type Props = {
  puente: Puente;
  marco: Marco;
  proyecto: Proyecto;
  /** Los del proyecto, con su estado de ahora. */
  hilos: Hilo[];
  alAbrir: (hilo: Hilo, nuevo: boolean) => void;
  /** El botón de abrir un hilo. */
  abrir: ReactNode;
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
  alTraer: () => void;
  /** Lo que se puede hacer con un hilo. `alHecho`: algo cambió. */
  acciones: (hilo: Hilo, nombre: string, alHecho: () => void) => ReactNode;
  /** Lo que hay en GitHub y los que empiezan después. */
  children: ReactNode;
};

/** Los hilos frente a lo publicado. Se usa con `key` del proyecto. */
export function Trabajo({ puente, marco, proyecto, hilos, alAbrir, abrir, nombreDe, alVer, alVerCambios, pideDe, ahora, repositorios, alTraer, acciones, children }: Props) {
  const [copias, setCopias] = useState<Copia[] | null>(null);
  const [mapa, setMapa] = useState<DatosDelMapa[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [viendo, setViendo] = useState<"mapa" | "copias" | "repositorios">("mapa");

  const leer = useCallback(() => {
    setError(null);
    puente.copias(proyecto.id).then(setCopias, (e) => setError(typeof e === "string" ? visible(e) : explicar(e)));
    // Comparar tarda más que listar: la lista no lo espera, y sin mapa sigue sirviendo.
    puente.mapa(proyecto.id).then(setMapa, () => setMapa([]));
  }, [puente, proyecto.id]);
  useEffect(leer, [leer, proyecto.otros.length]);

  const enMapa = useMemo(() => new Map(mapa?.flatMap((m) => m.trabajos).map((m) => [m.carpeta, m])), [mapa]);
  const dibujar = (trabajos: EnMapa[]) =>
    trabajos.map((m) => {
      const hilo = hilos.find((h) => h.id === m.hilo);
      const estado = hilo ? marcaDe(hilo, pideDe(hilo.id)) : { marca: "quieto" as const, texto: m.copia.tipo === "Sana" ? textos.estados.nuevo : t.sinCarpeta };
      return { ...m, ...estado, nombre: hilo ? nombreDe(hilo) : visible(nombreCopia(m)) };
    });

  const avanzan = hilos.filter((h) => h.copia !== null && h.padre === null && enMarcha(h)).length;
  const abiertos = hilos.filter((h) => h.copia !== null && h.padre === null && h.situacion === "Abierto").length;
  const dato = avanzan ? t.avanzan(avanzan) : abiertos ? t.abiertos(abiertos) : t.nadie;
  const todos = mapa?.flatMap((m) => dibujar(m.trabajos)) ?? [];
  const chocan = todos.filter((m) => m.union?.choca?.length);
  const detalle = !mapa ? t.buscando : chocan.length ? t.choca(chocan[0]!.nombre, chocan.length) : todos.some((m) => m.union?.choca) ? t.nadaChoca : t.detalle;
  const fallo = error && (
    <div className="vidrio denso aviso-suelto" role="alert">
      <p>{error}</p>
      <Boton onClick={leer}>{textos.fallo.reintentar}</Boton>
    </div>
  );

  if (viendo !== "mapa")
    return (
      <Pantalla
        {...marco}
        dato={viendo === "copias" ? (copias ? t.copias(copias.length) : t.buscando) : textos.repositorios.titulo(proyecto.otros.length + 1)}
        detalle={viendo === "copias" ? t.copiasDetalle : textos.repositorios.detalle}
        acciones={<Boton onClick={() => setViendo("mapa")}>{t.volverMapa}</Boton>}
      >
        {fallo}
        {viendo === "repositorios" ? (
          repositorios
        ) : (
          <Copias
            {...{ puente, proyecto, hilos, copias, nombreDe, alVer, alVerCambios, acciones }}
            enMapa={enMapa}
            releer={leer}
            alRetomado={(hilo) => alAbrir(hilo, !hilos.some((h) => h.id === hilo.id))}
            alFallar={setError}
          />
        )}
      </Pantalla>
    );

  const dibujados = mapa?.filter((m) => m.publicado && m.trabajos.length) ?? [];
  return (
    <Pantalla
      {...marco}
      dato={dato}
      detalle={detalle}
      acciones={
        <>
          <Mas
            grupos={[
              [
                { id: "copias", nombre: t.verCopias, detalle: t.verCopiasDetalle, icono: Layers, alElegir: () => setViendo("copias") },
                { id: "repositorios", nombre: t.repositorios, icono: FolderGit2, alElegir: () => setViendo("repositorios") },
                { id: "traer", nombre: textos.traer.boton, icono: Import, alElegir: alTraer },
              ],
            ]}
          />
          {abrir}
        </>
      }
    >
      {fallo}
      <Tarjeta vidrio="denso" className="trabajo-mapa" aria-label={textos.mapa.titulo}>
        {dibujados.map((m) => (
          <section key={m.repositorio} aria-label={visible(m.repositorio.split(/[\\/]/).at(-1)!)}>
            {dibujados.length > 1 && <h3>{visible(m.repositorio.split(/[\\/]/).at(-1)!)}</h3>}
            <Mapa
              datos={m}
              trabajos={dibujar(m.trabajos)}
              ahora={ahora}
              alElegir={(cual) => {
                const suyo = hilos.find((h) => h.id === cual.hilo);
                if (suyo) alVer(suyo);
                else setViendo("copias");
              }}
            />
          </section>
        ))}
        {!dibujados.length && <p className="trabajo-vacio">{!mapa || !copias ? t.buscando : copias.length ? t.sinMapa : t.vacio}</p>}
      </Tarjeta>
      <div className="trabajo-abajo">{children}</div>
    </Pantalla>
  );
}
