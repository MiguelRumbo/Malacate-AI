import type { Ia, Motivo } from "../../contratos";
import { textos } from "../../textos/es";
import { AvisoEstado } from "../../ui/AvisoEstado";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";

const t = textos.interrumpido;

function hora(segundos: number) {
  const cuando = new Date(segundos * 1000);
  const otroDia = cuando.toDateString() !== new Date().toDateString();
  return cuando.toLocaleString("es-MX", {
    hour: "2-digit",
    minute: "2-digit",
    hourCycle: "h23",
    ...(otroDia && { day: "numeric", month: "long" }),
  });
}

function partes(motivo: Motivo, ia: Ia) {
  switch (motivo.tipo) {
    case "SinCuota": {
      const { reinicio } = motivo.dato;
      return { titulo: t.SinCuota.titulo(textos.ias[ia]), sigue: reinicio === null ? t.sinHora : t.conHora(hora(reinicio)) };
    }
    case "SinSesion":
      return { titulo: t.SinSesion.titulo(textos.ias[ia]), sigue: t.SinSesion.sigue(textos.programas[ia]) };
    default:
      return t[motivo.tipo];
  }
}

export function Interrumpido({ motivo, ia, hayCola, alContinuar }: { motivo: Motivo; ia: Ia; hayCola: boolean; alContinuar: () => void }) {
  const { titulo, sigue } = partes(motivo, ia);
  return (
    <AvisoEstado
      titulo={titulo}
      conservado={hayCola ? `${t.conservado} ${t.colaGuardada}` : t.conservado}
      sigue={sigue}
      ia={ia}
      acciones={
        <Boton variante="principal" onClick={alContinuar}>
          {t.continuar}
        </Boton>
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
