import { ImagePlus, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { preparar, TIPOS } from "../../ui/imagen";
import { Boton } from "../../ui/Boton";

const t = textos.imagenes;
const VARIAS = 6;

function Imagen({ puente, id, nombre }: { puente: Puente; id: number; nombre: string }) {
  const [url, setUrl] = useState<string | null>(null);
  const [falta, setFalta] = useState(false);
  const [grande, setGrande] = useState(false);
  useEffect(() => {
    let suya: string | null = null;
    let vivo = true;
    puente.imagen(id).then(
      (datos) => {
        if (vivo) setUrl((suya = URL.createObjectURL(new Blob([datos]))));
      },
      () => vivo && setFalta(true),
    );
    return () => {
      vivo = false;
      if (suya) URL.revokeObjectURL(suya);
    };
  }, [puente, id]);
  if (falta) return <small>{t.falta}</small>;
  if (!url) return <span className="imagen-hueco" />;
  return (
    <button type="button" className={`imagen ${grande ? "grande" : ""}`} aria-expanded={grande} aria-label={grande ? t.achicar(nombre) : t.agrandar(nombre)} onClick={() => setGrande(!grande)}>
      <img src={url} alt="" />
    </button>
  );
}

export function Imagenes({ puente, ids }: { puente: Puente; ids: number[] }) {
  return (
    <div className="imagenes">
      {ids.map((id, i) => (
        <Imagen key={id} puente={puente} id={id} nombre={t.nombre(i + 1)} />
      ))}
    </div>
  );
}

/** Las que van a salir con el próximo mensaje. */
export function useImagenes(puente: Puente, proyecto: number) {
  const [puestas, setPuestas] = useState<number[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [cargando, setCargando] = useState(0);
  const elegir = useRef<HTMLInputElement>(null);

  async function poner(archivos: File[]) {
    setError(null);
    const caben = archivos.slice(0, Math.max(0, VARIAS - puestas.length - cargando));
    if (caben.length < archivos.length) setError(t.caben(VARIAS));
    setCargando((n) => n + caben.length);
    for (const archivo of caben) {
      try {
        const datos = await preparar(archivo).catch(() => Promise.reject({ tipo: "ImagenInvalida", dato: t.noEs }));
        const id = await puente.guardarImagen(proyecto, datos);
        setPuestas((p) => [...p, id]);
      } catch (e) {
        setError(explicar(e));
      } finally {
        setCargando((n) => n - 1);
      }
    }
  }

  const boton = (
    <>
      <Boton className="imagen-boton" aria-label={t.poner} title={t.poner} onClick={() => elegir.current?.click()}>
        <ImagePlus size={16} aria-hidden="true" />
      </Boton>
      <input
        ref={elegir}
        type="file"
        hidden
        multiple
        accept={TIPOS.join()}
        aria-label={t.poner}
        onChange={(e) => {
          void poner([...(e.target.files ?? [])]);
          e.target.value = "";
        }}
      />
    </>
  );
  const bandeja = (puestas.length > 0 || cargando > 0 || error) && (
    <div className="imagenes-bandeja">
      <div className="imagenes">
        {puestas.map((id, i) => (
          <span key={id}>
            <Imagen puente={puente} id={id} nombre={t.nombre(i + 1)} />
            <button type="button" className="imagen-quitar" aria-label={t.quitar(i + 1)} title={t.quitar(i + 1)} onClick={() => setPuestas((p) => p.filter((x) => x !== id))}>
              <X size={12} aria-hidden="true" />
            </button>
          </span>
        ))}
      </div>
      {cargando > 0 && <small role="status">{t.cargando}</small>}
      {puestas.length > 0 && <small>{t.sale}</small>}
      {error && <p role="alert">{error}</p>}
    </div>
  );
  return { puestas, cargando: cargando > 0, poner, boton, bandeja, quitar: (ids: number[]) => setPuestas((p) => p.filter((x) => !ids.includes(x))) };
}
