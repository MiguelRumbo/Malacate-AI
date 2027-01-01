import { X } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import type { Hilo } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import "./AvisoListo.css";

const DURA = 6000;

/** Un hilo que acabó mientras la persona veía otra cosa. Se usa con `key` del aviso. */
export function AvisoListo({ figura, hilo, nombre, alAbrir, alCerrar }: { figura: ReactNode; hilo: Hilo; nombre: string; alAbrir: () => void; alCerrar: () => void }) {
  const [encima, setEncima] = useState(false);
  useEffect(() => {
    if (encima) return;
    const reloj = setTimeout(alCerrar, DURA);
    return () => clearTimeout(reloj);
    // `alCerrar` cambia en cada dibujo de la app: no debe volver a empezar la cuenta.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [encima]);
  return (
    <div className="aviso-listo encima" role="status" onPointerEnter={() => setEncima(true)} onPointerLeave={() => setEncima(false)} onFocus={() => setEncima(true)} onBlur={() => setEncima(false)}>
      {figura}
      <div>
        <strong>{textos.avisoListo.titulo(nombre)}</strong>
        {hilo.ia && <small>{textos.avisoListo.detalle(textos.ias[hilo.ia])}</small>}
      </div>
      <Boton onClick={alAbrir}>{textos.avisoListo.abrir}</Boton>
      <Boton className="boton-icono boton-liso" aria-label={textos.avisoListo.cerrar} title={textos.avisoListo.cerrar} onClick={alCerrar}>
        <X size={16} aria-hidden="true" />
      </Boton>
    </div>
  );
}
