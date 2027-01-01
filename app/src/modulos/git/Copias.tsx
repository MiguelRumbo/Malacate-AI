import { useState, type ReactNode } from "react";
import type { Copia, EnMapa, Hilo, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Tarjeta } from "../../ui/Tarjeta";
import { hora } from "../../ui/hora";
import { queUne } from "./Mapa";
import { aMedias, nombreCopia, nombreHilo } from "./nombres";

const t = textos.trabajo;

function situacion({ estado }: Copia): string {
  if (estado.tipo !== "Sana") return estado.tipo === "Ilegible" ? `${t.Ilegible} ${visible(estado.dato)}` : t[estado.tipo];
  const { cambios, adelante } = estado.dato;
  const partes = [cambios > 0 && t.cambios(cambios), !!adelante && t.adelante(adelante), adelante === null && t.sinComparar];
  return partes.filter(Boolean).join(". ") || t.limpia;
}

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  hilos: Hilo[];
  copias: Copia[] | null;
  enMapa: Map<string, EnMapa>;
  nombreDe: (hilo: Hilo) => string;
  alVer: (hilo: Hilo) => void;
  alVerCambios: (hilo: Hilo) => void;
  acciones: (hilo: Hilo, nombre: string, alHecho: () => void) => ReactNode;
  releer: () => void;
  alRetomado: (hilo: Hilo) => void;
  alFallar: (motivo: string | null) => void;
};

/** Todas las copias del código, también las que quedaron a medias o en la papelera. */
export function Copias({ puente, proyecto, hilos, copias, enMapa, nombreDe, alVer, alVerCambios, acciones, releer, alRetomado, alFallar }: Props) {
  const [ocupado, setOcupado] = useState(false);

  async function retomar(copia: Copia) {
    if (ocupado) return;
    setOcupado(true);
    alFallar(null);
    try {
      alRetomado(await puente.retomarCopia(proyecto.id, copia.carpeta));
    } catch (e) {
      releer();
      alFallar(explicar(e));
    }
    setOcupado(false);
  }

  const papelera = hilos.filter((h) => h.situacion === "EnPapelera");
  const orden = copias && [...copias].sort((a, b) => Number(aMedias(b)) - Number(aMedias(a)));
  return (
    <>
      <Tarjeta vidrio="denso" aria-label={t.titulo} pie={orden?.length ? <p className="apoyo">{t.aviso}</p> : undefined}>
        {orden?.length === 0 && <p>{t.vacio}</p>}
        <ul className="lista copias">
          {orden?.map((copia) => {
            // Un ayudante en Plan comparte la carpeta de quien lo pidió: esa copia es de él.
            const suyos = hilos.filter((h) => h.copia === copia.carpeta);
            const hilo = suyos.find((h) => h.padre === null);
            const ayudante = hilo ? undefined : suyos[0];
            const nombre = ayudante ? nombreDe(ayudante) : hilo ? nombreHilo({ ...hilo, titulo: hilo.titulo ?? nombreCopia(copia) }) : visible(nombreCopia(copia));
            return (
              <li key={copia.carpeta} className="renglon" data-carpeta={copia.carpeta}>
                <div className="renglon-texto">
                  <strong>{nombre}</strong>
                  {hilo && (hilo.situacion === "Terminado" || hilo.situacion === "Archivado") && <small>{t.situacion[hilo.situacion]}</small>}
                  <small className={aMedias(copia) || copia.estado.tipo !== "Sana" ? "a-medias" : undefined}>{situacion(copia)}</small>
                  {copia.estado.tipo === "Sana" && enMapa.has(copia.carpeta) && <small>{queUne(enMapa.get(copia.carpeta)!)}</small>}
                  <small>
                    {copia.movida !== null && t.movida(hora(copia.movida / 1000))}{" "}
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
                      {acciones(hilo, nombre, releer)}
                    </details>
                  )}
                </div>
                {ayudante ? (
                  <Boton aria-label={`${t.abrir}: ${nombre}`} onClick={() => alVer(ayudante)}>
                    {t.abrir}
                  </Boton>
                ) : (
                  copia.estado.tipo === "Sana" && (
                    <Boton aria-label={`${hilo ? t.abrir : t.retomar}: ${nombre}`} aria-disabled={ocupado} onClick={() => void retomar(copia)}>
                      {hilo ? t.abrir : t.retomar}
                    </Boton>
                  )
                )}
              </li>
            );
          })}
        </ul>
      </Tarjeta>
      {papelera.length > 0 && (
        <Tarjeta titulo={t.papelera} nota={t.papeleraDetalle} aria-label={t.papelera}>
          <ul className="lista copias">
            {papelera.map((h) => (
              <li key={h.id} className="renglon">
                <div className="renglon-texto">
                  <strong>{nombreDe(h)}</strong>
                  {acciones(h, nombreDe(h), releer)}
                </div>
              </li>
            ))}
          </ul>
        </Tarjeta>
      )}
    </>
  );
}
