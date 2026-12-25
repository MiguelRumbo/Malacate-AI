import type { EnTuEquipo, FichaConector, Ia } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";

const t = textos.integraciones;

type Props = {
  hallado: EnTuEquipo[] | null;
  /** Ya está configurada en Malacate. */
  tiene: (h: EnTuEquipo) => boolean;
  ocupado: string | null;
  error: string | null;
  alConfigurar: (ficha: FichaConector) => void;
  alTraer: (h: EnTuEquipo) => void;
  alCerrar: () => void;
};

/** Lo que cada CLI trae por su cuenta. */
export function YaLoTienes({ hallado, tiene, ocupado, error, alConfigurar, alTraer, alCerrar }: Props) {
  const de = (ia: Ia) => hallado?.filter((h) => h.ia === ia) ?? [];
  const accion = (h: EnTuEquipo) => {
    if (h.clase === "Plugin") return <small>{t.soloDe(textos.ias[h.ia])}</small>;
    if (tiene(h)) return <small>{t.yaEsta}</small>;
    const nombre = visible(h.nombre);
    if (h.clase === "Skill")
      return (
        <Boton aria-label={`${t.traer}: ${nombre}`} aria-disabled={!!ocupado} onClick={() => alTraer(h)}>
          {t.traer}
        </Boton>
      );
    const { ficha } = h;
    if (!ficha) return <small>{t.soloNombre}</small>;
    return (
      <Boton aria-label={`${t.configurar}: ${nombre}`} onClick={() => alConfigurar(ficha)}>
        {t.configurar}
      </Boton>
    );
  };
  return (
    <aside className="integraciones-panel" aria-label={t.enEquipo}>
      <h2>{t.enEquipo}</h2>
      <p>{t.enEquipoDetalle}</p>
      {error && <p role="alert">{error}</p>}
      {ocupado && <p role="status">{ocupado}</p>}
      {hallado?.length === 0 && <p>{t.nadaEnEquipo}</p>}
      {(Object.keys(textos.ias) as Ia[])
        .filter((ia) => de(ia).length > 0)
        .map((ia) => (
          <section key={ia} className={`ia-${ia}`}>
            <h3>
              <span className="punto" aria-hidden="true" /> {textos.ias[ia]}
            </h3>
            <ul>
              {de(ia).map((h) => (
                <li key={`${h.clase} ${h.nombre}`} className="integraciones-hallada">
                  <span>
                    {visible(h.nombre)} <small>{t.clases[h.clase]}</small>
                  </span>
                  {accion(h)}
                </li>
              ))}
            </ul>
          </section>
        ))}
      <div className="integraciones-botones">
        <Boton onClick={alCerrar}>{t.cerrar}</Boton>
      </div>
    </aside>
  );
}
