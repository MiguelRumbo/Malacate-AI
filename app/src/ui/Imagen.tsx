import { useEffect, useState } from "react";
import { textos } from "../textos/es";
import "./Imagen.css";

const t = textos.imagenes;

type Props = { leer: (id: number) => Promise<ArrayBuffer>; id: number; nombre: string; entera?: boolean };

/** Una imagen guardada, chica; al pulsarla se ve grande. */
export function Imagen({ leer, id, nombre, entera }: Props) {
  const [url, setUrl] = useState<string | null>(null);
  const [falta, setFalta] = useState(false);
  const [grande, setGrande] = useState(false);
  useEffect(() => {
    let suya: string | null = null;
    let vivo = true;
    leer(id).then(
      (datos) => {
        if (vivo) setUrl((suya = URL.createObjectURL(new Blob([datos]))));
      },
      () => vivo && setFalta(true),
    );
    return () => {
      vivo = false;
      if (suya) URL.revokeObjectURL(suya);
    };
  }, [leer, id]);
  if (falta) return <small>{t.falta}</small>;
  if (!url) return <span className="imagen-hueco" />;
  return (
    <button type="button" className={`imagen ${entera ? "entera" : ""} ${grande ? "grande" : ""}`} aria-expanded={grande} aria-label={grande ? t.achicar(nombre) : t.agrandar(nombre)} onClick={() => setGrande(!grande)}>
      <img src={url} alt="" />
    </button>
  );
}
