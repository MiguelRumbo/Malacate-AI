import { useState } from "react";
import type { ClaseDeHallazgo, ConectorDeCuenta, EnTuEquipo, FichaConector, Ia, SinCuenta } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";

const t = textos.integraciones;
const DE_CUENTA = "@cuenta";
const SUELTAS = "@sueltas";
const CLASES = ["Complemento", "Skill", "Agente", "Conector", "Instrucciones"] as const;

/** «69 skills, 26 agentes y 2 conectores». */
export function contar(cosas: { clase: ClaseDeHallazgo }[]): string {
  const partes = CLASES.map((c) => [c, cosas.filter((x) => x.clase === c).length] as const).filter(([, n]) => n);
  return new Intl.ListFormat("es", { type: "conjunction" }).format(partes.map(([c, n]) => t.cuantas[c](n)));
}

type Props = {
  ia: Ia;
  cosas: EnTuEquipo[];
  cuenta: ConectorDeCuenta[];
  /** Ya contestó su cuenta. */
  buscada: boolean;
  /** Por qué no se sabe qué hay en su cuenta. */
  falta: SinCuenta | null;
  preguntando: boolean;
  /** Trabaja en este proyecto. */
  aqui: boolean;
  /** Ya está en Malacate. */
  tiene: (h: EnTuEquipo) => boolean;
  ocupado: string | null;
  error: string | null;
  alConfigurar: (ficha: FichaConector) => void;
  alTraer: (h: EnTuEquipo) => void;
  alVerGuia: () => void;
  alUsarDeCuenta: (c: ConectorDeCuenta) => void;
  alCerrar: () => void;
};

/** Lo que una IA tiene por su cuenta: en este equipo, por plugin, y en su cuenta. Se usa con `key` de la IA. */
export function LoQueTrae({ ia, cosas, cuenta, buscada, falta, preguntando, aqui, tiene, ocupado, error, alConfigurar, alTraer, alVerGuia, alUsarDeCuenta, alCerrar }: Props) {
  const [texto, setTexto] = useState("");
  const nombreIa = textos.ias[ia];
  const servicio = t.servicios[ia];
  const llano = (x: string) => x.toLocaleLowerCase("es").normalize("NFD").replace(/\p{M}/gu, "");
  const busca = llano(texto.trim());
  const vistas = busca ? cosas.filter((h) => llano(`${h.nombre} ${h.detalle}`).includes(busca)) : cosas;
  // Primero lo de su cuenta; después lo suelto y cada plugin.
  const grupoDe = (h: EnTuEquipo) => h.plugin ?? (h.cuenta ? DE_CUENTA : SUELTAS);
  const orden = (g: string) => [DE_CUENTA, SUELTAS].indexOf(g) + 1 || 3;
  const grupos = [...new Set(vistas.map(grupoDe))].sort((a, b) => orden(a) - orden(b) || a.localeCompare(b));

  const accion = (h: EnTuEquipo) => {
    if (h.clase === "Complemento" || h.clase === "Instrucciones" || h.llega === "Apagada") return null;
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
      {!aqui && <p>{t.noTrabaja}</p>}
      {servicio && (
        <section aria-label={t.enCuenta(servicio)}>
          <h3>{t.enCuenta(servicio)}</h3>
          {cuenta.length > 0 && <p>{t.enCuentaDetalle}</p>}
          {preguntando && <p role="status">{t.buscandoCuenta}</p>}
          {falta ? <p role="alert">{t.noSePudo[falta](nombreIa)}</p> : buscada && !cuenta.length && <p>{t.nadaEnCuenta(servicio)}</p>}
          {falta && falta !== "NoContesto" && <Boton onClick={alVerGuia}>{textos.guiaCli.abrir}</Boton>}
          <ul>
            {cuenta.map((c) => (
              <li key={c.id} className="integraciones-hallada">
                <span>
                  <strong>{visible(c.nombre)}</strong>
                  {!c.listo && <small className="integraciones-para">{t.porConectar}</small>}
                </span>
                <Interruptor etiqueta={t.usarDeCuenta(visible(c.nombre))} encendido={c.usa} disabled={!!ocupado || !aqui || (!c.listo && !c.usa)} alCambiar={() => alUsarDeCuenta(c)} />
              </li>
            ))}
          </ul>
          {t.loQueNoSeVe[ia] && <p>{t.loQueNoSeVe[ia]}</p>}
        </section>
      )}
      {t.noDice[ia] && <p>{t.noDice[ia]}</p>}
      {cosas.length > 8 && <input type="search" className="integraciones-busca" aria-label={t.buscarEn(nombreIa)} placeholder={t.buscarEn(nombreIa)} value={texto} onChange={(e) => setTexto(e.target.value)} />}
      {!cosas.length ? <p>{t.nadaTrae}</p> : !vistas.length ? <p>{t.sinCoincidencias}</p> : <p>{t.traerDetalle}</p>}
      {grupos.map((grupo) => {
        const todas = vistas.filter((h) => grupoDe(h) === grupo);
        const complemento = todas.find((h) => h.clase === "Complemento");
        const suyas = todas.filter((h) => h !== complemento);
        const porBajar = complemento?.llega === "NoLlega";
        const suelto = grupo === DE_CUENTA || grupo === SUELTAS;
        const nombre = grupo === DE_CUENTA ? t.skillsDeCuenta(servicio ?? nombreIa) : grupo === SUELTAS ? t.sueltas : visible(grupo.split("@")[0]!);
        return (
          // Al buscar se abren todos.
          <details key={`${grupo} ${!!busca}`} open={!!busca || grupos.length === 1 || (suelto && suyas.length < 8)}>
            <summary>
              <strong>{nombre}</strong>
              <small>{[contar(suyas), !suelto && todas[0]!.cuenta && t.pluginDeCuenta, estado(suyas.length ? suyas : todas)].filter(Boolean).join(" · ")}</small>
            </summary>
            {complemento?.detalle && <p>{visible(complemento.detalle)}</p>}
            {complemento && !suyas.length && <p>{porBajar ? t.porBajar(nombreIa) : t.sinPartes}</p>}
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
