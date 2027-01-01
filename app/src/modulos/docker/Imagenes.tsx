import { useCallback, useEffect, useState } from "react";
import type { ImagenDocker } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { explicarDocker } from "./explicar";

const t = textos.docker;

export function Imagenes({ puente }: { puente: Puente }) {
  const [lista, setLista] = useState<ImagenDocker[] | null>(null);
  const [quitando, setQuitando] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const leer = useCallback(() => puente.dockerImagenes().then(setLista, (e) => setError(explicarDocker(e))), [puente]);
  useEffect(() => void leer(), [leer]);

  async function quitar(imagen: ImagenDocker) {
    setOcupado(true);
    setError(null);
    // Con nombre se quita solo ese nombre; otro puede seguir usando la misma.
    await puente.dockerQuitarImagen(imagen.nombre ?? imagen.id).catch((e) => setError(explicarDocker(e)));
    await leer();
    setQuitando(null);
    setOcupado(false);
  }

  return (
    <Tarjeta vidrio="denso" className="recorre docker-imagenes">
      {error && <p role="alert">{error}</p>}
      {!lista && !error && <p role="status">{t.buscando}</p>}
      {lista?.length === 0 && <p>{t.sinImagenes}</p>}
      <ul className="lista">
        {lista?.map((i) => {
          const nombre = i.nombre ?? t.sinNombre;
          const clave = `${i.id} ${i.nombre}`;
          return (
            <li key={clave}>
              <Renglon nombre={quitando === clave ? t.seguroImagen(nombre) : nombre} detalle={`${i.tamano}, ${i.creada}`}>
                {quitando === clave ? (
                  <div className="campo-acciones">
                    <Boton variante="grana" disabled={ocupado} onClick={() => void quitar(i)}>
                      {t.siQuitar}
                    </Boton>
                    <Boton disabled={ocupado} onClick={() => setQuitando(null)}>
                      {t.conservar}
                    </Boton>
                  </div>
                ) : (
                  <Boton disabled={ocupado} aria-label={`${t.ordenes.Quitar} ${nombre}`} onClick={() => setQuitando(clave)}>
                    {t.ordenes.Quitar}
                  </Boton>
                )}
              </Renglon>
            </li>
          );
        })}
      </ul>
    </Tarjeta>
  );
}
