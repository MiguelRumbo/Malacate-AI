import { useCallback, useEffect, useState } from "react";
import type { ImagenDocker } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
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
    <ul className="docker-imagenes">
      {error && <li role="alert">{error}</li>}
      {!lista && !error && <li>{t.buscando}</li>}
      {lista?.length === 0 && <li>{t.sinImagenes}</li>}
      {lista?.map((i) => {
        const nombre = i.nombre ?? t.sinNombre;
        const clave = `${i.id} ${i.nombre}`;
        return (
          <li key={clave}>
            <div>
              <span>{quitando === clave ? t.seguroImagen(nombre) : nombre}</span>
              <small>
                {i.tamano} · {i.creada}
              </small>
            </div>
            {quitando === clave ? (
              <>
                <Boton disabled={ocupado} onClick={() => void quitar(i)}>
                  {t.siQuitar}
                </Boton>
                <Boton disabled={ocupado} onClick={() => setQuitando(null)}>
                  {t.conservar}
                </Boton>
              </>
            ) : (
              <Boton disabled={ocupado} aria-label={`${t.ordenes.Quitar} ${nombre}`} onClick={() => setQuitando(clave)}>
                {t.ordenes.Quitar}
              </Boton>
            )}
          </li>
        );
      })}
    </ul>
  );
}
