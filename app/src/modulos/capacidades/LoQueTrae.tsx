import { useState } from "react";
import type { ClaseDeHallazgo, ConectorDeCuenta, EnTuEquipo, FichaConector, Ia } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";

const t = textos.integraciones;
const CLASES = ["Skill", "Agente", "Conector", "Instrucciones"] as const;

/** «69 skills, 26 agentes y 2 conectores». */
export function contar(cosas: { clase: ClaseDeHallazgo }[]): string {
  const partes = CLASES.map((c) => [c, cosas.filter((x) => x.clase === c).length] as const).filter(([, n]) => n);
  return new Intl.ListFormat("es", { type: "conjunction" }).format(partes.map(([c, n]) => t.cuantas[c](n)));
}

type Props = {
  ia: Ia;
  cosas: EnTuEquipo[];
  cuenta: ConectorDeCuenta[];
  /** Ya se le preguntó a la cuenta en esta pantalla. */
  buscada: boolean;
  /** No se le pudo preguntar. */
  fallo: boolean;
  /** Ya está en Malacate. */
  tiene: (h: EnTuEquipo) => boolean;
  ocupado: string | null;
  error: string | null;
  alConfigurar: (ficha: FichaConector) => void;
  alTraer: (h: EnTuEquipo) => void;
  alBuscarCuenta: () => void;
  alUsarDeCuenta: (c: ConectorDeCuenta) => void;
  alCerrar: () => void;
};

/** Lo que una IA tiene por su cuenta: en este equipo, por plugin, y en su cuenta. Se usa con `key` de la IA. */
export function LoQueTrae({ ia, cosas, cuenta, buscada, fallo, tiene, ocupado, error, alConfigurar, alTraer, alBuscarCuenta, alUsarDeCuenta, alCerrar }: Props) {
  const [texto, setTexto] = useState("");
  const nombreIa = textos.ias[ia];
  const servicio = t.servicios[ia];
  const llano = (x: string) => x.toLocaleLowerCase("es").normalize("NFD").replace(/\p{M}/gu, "");
  const busca = llano(texto.trim());
  const vistas = busca ? cosas.filter((h) => llano(`${h.nombre} ${h.detalle}`).includes(busca)) : cosas;
  // Primero lo suelto; después, cada plugin.
  const grupos = [...new Set(vistas.map((h) => h.plugin))].sort((a, b) => (a === null ? -1 : b === null ? 1 : a.localeCompare(b)));

  const accion = (h: EnTuEquipo) => {
    if (h.clase === "Instrucciones" || h.llega === "Apagada") return null;
    if (tiene(h)) return <small>{t.yaEsta}</small>;
    const nombre = visible(h.nombre);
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

  const fila = (h: EnTuEquipo) => (
    <li key={`${h.clase} ${h.nombre}`} className="integraciones-hallada">
      <span>
        <strong>{visible(h.plugin ? h.nombre.slice(h.nombre.indexOf(":") + 1) : h.nombre)}</strong> <small>{t.clases[h.clase]}</small>
        <small className="integraciones-para">{h.clase === "Instrucciones" ? t.instruccionesTuyas : visible(h.detalle)}</small>
        {h.llega === "NoLlega" && <small className="integraciones-para">{t.llega.NoLlega(nombreIa)}</small>}
      </span>
      {accion(h)}
    </li>
  );

  /** Lo que vale para todo el grupo. */
  const estado = (suyas: EnTuEquipo[]) => {
    const hay = (llega: EnTuEquipo["llega"]) => suyas.some((h) => h.llega === llega);
    return hay("Apagada") ? t.llega.Apagada(nombreIa) : hay("Dada") ? t.llega.Dada : hay("Sola") ? t.llega.Sola : hay("NoLlega") ? "" : t.llega.PorConfigurar;
  };

  return (
    <aside className="integraciones-panel" aria-label={t.trae(nombreIa)}>
      <h2 className={`ia-${ia}`}>
        <span className="punto" aria-hidden="true" /> {t.trae(nombreIa)}
      </h2>
      {error && <p role="alert">{error}</p>}
      {ocupado && <p role="status">{ocupado}</p>}
      {servicio && (
        <section aria-label={t.enCuenta(servicio)}>
          <h3>{t.enCuenta(servicio)}</h3>
          {cuenta.length > 0 && <p>{t.enCuentaDetalle}</p>}
          {fallo ? <p role="alert">{t.noSePudoCuenta(nombreIa)}</p> : buscada && !cuenta.length && <p>{t.nadaEnCuenta}</p>}
          <ul>
            {cuenta.map((c) => (
              <li key={c.id} className="integraciones-hallada">
                <span>
                  <strong>{visible(c.nombre)}</strong>
                  {!c.listo && <small className="integraciones-para">{t.porConectar}</small>}
                </span>
                <Interruptor etiqueta={t.usarDeCuenta(visible(c.nombre))} encendido={c.usa} disabled={!!ocupado || (!c.listo && !c.usa)} alCambiar={() => alUsarDeCuenta(c)} />
              </li>
            ))}
          </ul>
          <Boton aria-disabled={!!ocupado} onClick={alBuscarCuenta}>
            {t.buscarCuenta}
          </Boton>
        </section>
      )}
      {cosas.length > 8 && <input type="search" className="integraciones-busca" aria-label={t.buscarEn(nombreIa)} placeholder={t.buscarEn(nombreIa)} value={texto} onChange={(e) => setTexto(e.target.value)} />}
      {!cosas.length ? <p>{t.nadaTrae}</p> : !vistas.length ? <p>{t.sinCoincidencias}</p> : <p>{t.traerDetalle}</p>}
      {grupos.map((plugin) => {
        const suyas = vistas.filter((h) => h.plugin === plugin);
        return (
          // Al buscar se abren todos.
          <details key={`${plugin} ${!!busca}`} open={!!busca || grupos.length === 1 || (plugin === null && suyas.length < 8)}>
            <summary>
              <strong>{plugin === null ? t.sueltas : visible(plugin.split("@")[0]!)}</strong>
              <small>{[contar(suyas), estado(suyas)].filter(Boolean).join(" · ")}</small>
            </summary>
            <ul>{suyas.map(fila)}</ul>
          </details>
        );
      })}
      <div className="integraciones-botones">
        <Boton onClick={alCerrar}>{t.cerrar}</Boton>
      </div>
    </aside>
  );
}
