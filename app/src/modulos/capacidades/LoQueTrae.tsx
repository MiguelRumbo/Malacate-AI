import { useState } from "react";
import type { ConectorDeCuenta, EnTuEquipo, Ia, SinCuenta } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { comoLlega, contar, Hallada, type ConHallados } from "./Hallado";

const t = textos.integraciones;
const DE_CUENTA = "@cuenta";
const SUELTAS = "@sueltas";
type Props = ConHallados & {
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

  return (
    <Tarjeta
      className={`recorre ia-${ia}`}
      aria-label={t.trae(nombreIa)}
      titulo={
        <>
          <span className="punto" aria-hidden="true" /> {t.trae(nombreIa)}
        </>
      }
      nota={!aqui ? t.noTrabaja : undefined}
      pie={<Boton onClick={alCerrar}>{t.cerrar}</Boton>}
    >
      {error && <p role="alert">{error}</p>}
      {ocupado && <p role="status">{ocupado}</p>}
      {servicio && (
        <section aria-label={t.enCuenta(servicio)}>
          <h3>{t.enCuenta(servicio)}</h3>
          {cuenta.length > 0 && <p className="apoyo">{t.enCuentaDetalle}</p>}
          {preguntando && <p role="status">{t.buscandoCuenta}</p>}
          {falta ? <p role="alert">{t.noSePudo[falta](nombreIa)}</p> : buscada && !cuenta.length && <p>{t.nadaEnCuenta(servicio)}</p>}
          {falta && falta !== "NoContesto" && <Boton onClick={alVerGuia}>{textos.guiaCli.abrir}</Boton>}
          <ul className="lista">
            {cuenta.map((c) => (
              <li key={c.id}>
                <Renglon nombre={visible(c.nombre)} detalle={!c.listo && t.porConectar}>
                  <Interruptor etiqueta={t.usarDeCuenta(visible(c.nombre))} encendido={c.usa} disabled={!!ocupado || !aqui || (!c.listo && !c.usa)} alCambiar={() => alUsarDeCuenta(c)} />
                </Renglon>
              </li>
            ))}
          </ul>
          {t.loQueNoSeVe[ia] && <p className="apoyo">{t.loQueNoSeVe[ia]}</p>}
        </section>
      )}
      {t.noDice[ia] && <p className="apoyo">{t.noDice[ia]}</p>}
      {cosas.length > 8 && <input type="search" className="entrada" aria-label={t.buscarEn(nombreIa)} placeholder={t.buscarEn(nombreIa)} value={texto} onChange={(e) => setTexto(e.target.value)} />}
      {!cosas.length ? <p>{t.nadaTrae}</p> : !vistas.length && <p>{t.sinCoincidencias}</p>}
      {grupos.map((grupo) => {
        const todas = vistas.filter((h) => grupoDe(h) === grupo);
        const complemento = todas.find((h) => h.clase === "Complemento");
        const suyas = todas.filter((h) => h !== complemento);
        const porBajar = complemento?.llega === "NoLlega";
        const suelto = grupo === DE_CUENTA || grupo === SUELTAS;
        const nombre = grupo === DE_CUENTA ? t.skillsDeCuenta(servicio ?? nombreIa) : grupo === SUELTAS ? t.sueltas : visible(grupo.split("@")[0]!);
        return (
          // Al buscar se abren todos.
          <details key={`${grupo} ${!!busca}`} open={!!busca || grupos.length === 1}>
            <summary>
              <span className="renglon-texto">
                <span>{nombre}</span>
                <small>{[contar(suyas), !suelto && todas[0]!.cuenta && t.pluginDeCuenta, comoLlega(ia, suyas.length ? suyas : todas)].filter(Boolean).join(", ")}</small>
              </span>
            </summary>
            {complemento?.detalle && <p>{visible(complemento.detalle)}</p>}
            {complemento && !suyas.length && <p>{porBajar ? t.porBajar(nombreIa) : t.sinPartes}</p>}
            <ul className="lista">
              {suyas.map((h) => (
                <li key={`${h.clase} ${h.nombre}`}>
                  <Hallada h={h} {...{ tiene, ocupado, alConfigurar, alTraer }} />
                </li>
              ))}
            </ul>
          </details>
        );
      })}
    </Tarjeta>
  );
}
