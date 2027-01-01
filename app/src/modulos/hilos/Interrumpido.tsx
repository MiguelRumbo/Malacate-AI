import type { Hilo, Ia, Motivo } from "../../contratos";
import { textos } from "../../textos/es";
import { AvisoEstado } from "../../ui/AvisoEstado";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { esHoy, hora } from "../../ui/hora";

const t = textos.interrumpido;

/** Se detuvo sin que la persona lo pidiera. */
export const detenido = ({ estado }: Hilo) => estado.tipo === "Interrumpido" && estado.dato.tipo !== "Detenido";

export function partes(motivo: Motivo, ia: Ia) {
  switch (motivo.tipo) {
    case "SinCuota": {
      const { reinicio } = motivo.dato;
      return { titulo: t.SinCuota.titulo(textos.ias[ia]), sigue: reinicio === null ? t.sinHora : t.conHora(hora(reinicio)) };
    }
    case "SinSesion":
      return { titulo: t.SinSesion.titulo(textos.ias[ia]), sigue: t.SinSesion.sigue(textos.programas[ia]) };
    case "AppCerrada":
      return { titulo: t.AppCerrada.titulo, sigue: t.AppCerrada.sigue(textos.ias[ia]) };
    default:
      return t[motivo.tipo];
  }
}

type Props = {
  motivo: Motivo;
  ia: Ia;
  hayCola: boolean;
  /** Otras IAs del proyecto que se pueden usar; las que tienen cuota, primero. */
  otras: { ia: Ia; conCuota: boolean }[];
  alContinuar: (ia: Ia | null) => void;
};

export function Interrumpido({ motivo, ia, hayCola, otras, alContinuar }: Props) {
  const { titulo, sigue } = partes(motivo, ia);
  const conOtra = motivo.tipo === "SinCuota" && !!otras[0]?.conCuota;
  return (
    <AvisoEstado
      titulo={titulo}
      conservado={hayCola ? t.colaGuardada : ""}
      sigue={sigue}
      ia={ia}
      acciones={
        <>
          <Boton variante={conOtra ? "secundario" : "principal"} onClick={() => alContinuar(null)}>
            {t.continuar}
          </Boton>
          {otras.slice(0, 2).map((otra, i) => (
            <Boton key={otra.ia} variante={conOtra && i === 0 ? "principal" : "secundario"} onClick={() => alContinuar(otra.ia)}>
              {t.seguirCon(textos.ias[otra.ia])}
            </Boton>
          ))}
        </>
      }
    >
      {motivo.tipo === "Error" && (
        <details className="hilo-error">
          <summary>{t.verError}</summary>
          <pre>{visible(motivo.dato)}</pre>
        </details>
      )}
    </AvisoEstado>
  );
}

export function EsperaLugar({ ia, alCancelar }: { ia: Ia; alCancelar: () => void }) {
  const e = textos.espera;
  return (
    <AvisoEstado titulo={e.lugar} conservado={e.cola} sigue={e.lugarSigue} ia={ia} acciones={<Boton onClick={alCancelar}>{e.cancelar}</Boton>} />
  );
}

export function EsperaCuota({ ia, hasta, hayCola, alCancelar }: { ia: Ia; hasta: number; hayCola: boolean; alCancelar: () => void }) {
  const e = textos.espera;
  return (
    <AvisoEstado
      titulo={(esHoy(hasta) ? e.hoy : e.otroDia)(hora(hasta))}
      conservado={hayCola ? t.colaGuardada : e.cola}
      sigue=""
      ia={ia}
      acciones={<Boton onClick={alCancelar}>{e.cancelar}</Boton>}
    />
  );
}
