import type { ReactNode } from "react";
import type { Envio, Hilo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { CajaEscribir } from "../../ui/CajaEscribir";
import { useImagenes } from "./Imagenes";

type Props = {
  puente: Puente;
  hilo: Hilo;
  eleccion: Omit<Envio, "texto">;
  controles: ReactNode;
  marcador: string;
  trabajando: boolean;
  estado?: string;
  borrador: string;
  alEscribir: (texto: string) => void;
  alDetener: () => void;
  alEnviado: () => void;
};

/** La caja con sus imágenes. En Inicio le escribe al chat del proyecto; en un hilo, a ese hilo. */
export function Escribir({ puente, hilo, eleccion, controles, marcador, trabajando, estado, borrador, alEscribir, alDetener, alEnviado }: Props) {
  const imagenes = useImagenes(puente, hilo.proyecto);
  return (
    <CajaEscribir
      alEnviar={async (texto) => {
        if (imagenes.cargando) throw { tipo: "ImagenInvalida", dato: textos.imagenes.cargando };
        const van = imagenes.puestas;
        await puente.enviar(hilo.id, { texto: texto.trim() ? texto : textos.imagenes.sola(van.length), ...eleccion, ...(van.length && { imagenes: van }) });
        imagenes.quitar(van);
        alEnviado();
      }}
      trabajando={trabajando}
      alDetener={alDetener}
      adjuntos={imagenes.bandeja}
      sinTexto={imagenes.puestas.length > 0}
      alPegarArchivos={(archivos) => void (archivos.length ? imagenes.poner(archivos) : imagenes.ponerCopiada())}
      controles={
        <>
          {imagenes.boton}
          {controles}
        </>
      }
      estado={estado}
      marcador={marcador}
      explicar={(e) => `${textos.caja.noSeEnvio} ${explicar(e)}`}
      textoInicial={borrador}
      alEscribir={alEscribir}
    />
  );
}
