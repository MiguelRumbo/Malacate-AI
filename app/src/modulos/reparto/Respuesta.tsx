import type { Eleccion, Ia } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { esHoy, hora } from "../../ui/hora";

const t = textos.quien;

const cuando = (segundos: number) => (esHoy(segundos) ? textos.nudo.hoy : textos.nudo.otroDia)(hora(segundos)).toLowerCase();

/** Quién lo haría y por qué. */
export function Respuesta({ eleccion: e, nombreModelo }: { eleccion: Eleccion; nombreModelo: (ia: Ia, id: string | null) => string | null }) {
  if (e.tipo === "Trabaja") {
    const { ia, modelo, esfuerzo, regla } = e.dato;
    const cuanto = esfuerzo && (textos.esfuerzos.nombres as Record<string, string>)[esfuerzo];
    return (
      <>
        <strong>{t.hace(textos.ias[ia], nombreModelo(ia, modelo), cuanto?.toLowerCase())}</strong>
        <p>{regla ? t.porRegla(visible(regla)) : t.sinRegla}</p>
      </>
    );
  }
  if (e.tipo === "Espera") return <p>{t.espera(textos.ias[e.dato.ia], cuando(e.dato.hasta))}</p>;
  if (e.tipo === "SinCuota") return <p>{e.dato.reinicio === null ? t.sinCuota : t.sinCuotaHasta(cuando(e.dato.reinicio))}</p>;
  return <p>{e.tipo === "Pregunta" ? t.pregunta : e.tipo === "SinModo" ? t.sinModo : t.sinPermitidas}</p>;
}
