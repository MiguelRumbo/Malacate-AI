import type { ClaseDeHallazgo, EnTuEquipo, FichaConector, Ia } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";

const t = textos.integraciones;
const CLASES = ["Complemento", "Skill", "Agente", "Conector", "Instrucciones"] as const;

/** «69 skills, 26 agentes y 2 conectores». */
export function contar(cosas: { clase: ClaseDeHallazgo }[]): string {
  const partes = CLASES.map((c) => [c, cosas.filter((x) => x.clase === c).length] as const).filter(([, n]) => n);
  return new Intl.ListFormat("es", { type: "conjunction" }).format(partes.map(([c, n]) => t.cuantas[c](n)));
}

export type ConHallados = {
  /** Ya está en Malacate. */
  tiene: (h: EnTuEquipo) => boolean;
  ocupado: string | null;
  error: string | null;
  alConfigurar: (ficha: FichaConector) => void;
  alTraer: (h: EnTuEquipo) => void;
};

/** Sin el nombre del plugin. */
export const nombreSuelto = (h: EnTuEquipo) => visible(h.plugin ? h.nombre.slice(h.nombre.indexOf(":") + 1) : h.nombre);

/** Algo que una IA ya trae y, si se puede, cómo compartirlo. */
export function Hallada({ h, tiene, ocupado, alConfigurar, alTraer }: { h: EnTuEquipo } & Omit<ConHallados, "error">) {
  const nombre = visible(h.nombre);
  const accion = () => {
    if (h.clase === "Complemento" || h.clase === "Instrucciones" || h.llega === "Apagada") return null;
    if (tiene(h)) return <small>{t.yaEsta}</small>;
    if (h.clase !== "Conector")
      return (
        <Boton aria-label={`${t.traer}: ${nombre}`} aria-disabled={!!ocupado} onClick={() => alTraer(h)}>
          {t.traer}
        </Boton>
      );
    const { ficha } = h;
    return ficha ? (
      <Boton aria-label={`${t.configurar}: ${nombre}`} onClick={() => alConfigurar(ficha)}>
        {t.configurar}
      </Boton>
    ) : (
      <small>{t.soloNombre}</small>
    );
  };
  return (
    <Renglon
      nombre={
        <>
          {nombreSuelto(h)} <small>{t.clases[h.clase]}</small>
        </>
      }
      detalle={[h.clase === "Instrucciones" ? t.instruccionesTuyas : visible(h.detalle), h.llega === "NoLlega" && h.clase !== "Complemento" && t.llega.NoLlega(textos.ias[h.ia])].filter(Boolean).join(" ")}
    >
      {accion()}
    </Renglon>
  );
}

/** Lo que vale para todo el grupo. */
export function comoLlega(ia: Ia, suyas: EnTuEquipo[]) {
  const hay = (llega: EnTuEquipo["llega"]) => suyas.some((h) => h.llega === llega);
  return hay("Apagada") ? t.llega.Apagada(textos.ias[ia]) : hay("Dada") ? t.llega.Dada : hay("Sola") ? t.llega.Sola : hay("NoLlega") ? "" : t.llega.PorConfigurar;
}

/** Un complemento con sus partes, o algo suelto que una o varias IAs ya traen. Se usa con `key` de cuál. */
export function DetalleHallado({ nombre, que, cosas, ...resto }: { nombre: string; que: string; cosas: EnTuEquipo[] } & ConHallados) {
  const complemento = cosas.find((h) => h.clase === "Complemento");
  const ias = [...new Set(cosas.map((h) => h.ia))];
  const partes = cosas.filter((h) => h.clase !== "Complemento");
  // Lo suelto que traen varias es lo mismo: se comparte desde cualquiera.
  const vistas = complemento || partes[0]?.plugin ? partes.filter((h) => h.ia === ias[0]) : partes.slice(0, 1);
  return (
    <Tarjeta className="recorre" titulo={nombre} nota={que} aria-label={nombre}>
      {complemento?.detalle && <p>{visible(complemento.detalle)}</p>}
      {complemento && !partes.length && <p>{complemento.llega === "NoLlega" ? t.porBajar(textos.ias[complemento.ia]) : t.sinPartes}</p>}
      <div className="lista">
        {ias.map((ia) => (
          <Renglon
            key={ia}
            className={`ia-${ia}`}
            nombre={
              <>
                <span className="punto" aria-hidden="true" /> {textos.ias[ia]}
              </>
            }
          >
            <small>{comoLlega(ia, partes.length ? partes.filter((h) => h.ia === ia) : cosas.filter((h) => h.ia === ia))}</small>
          </Renglon>
        ))}
      </div>
      <ul className="lista integraciones-partes">
        {vistas.map((h) => (
          <li key={`${h.clase} ${h.nombre}`}>
            <Hallada h={h} {...resto} />
          </li>
        ))}
      </ul>
      {vistas.length > 0 && vistas.some((h) => h.clase !== "Instrucciones") && <p className="apoyo">{t.traerDetalle}</p>}
      {resto.error && <p role="alert">{resto.error}</p>}
      {resto.ocupado && <p role="status">{resto.ocupado}</p>}
    </Tarjeta>
  );
}
