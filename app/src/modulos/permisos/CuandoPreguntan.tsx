import { ChevronRight, Lock } from "lucide-react";
import { useState } from "react";
import type { Modo } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Radios, Tarjeta } from "../../ui/Tarjeta";
import type { ReglasDelProyecto } from "./useReglas";

const t = textos.reglas;
const MODOS = (["Plan", "Preguntar", "Auto", "SinFreno"] as const).map((id) => ({ id, ...t.modos[id] }));

type Props = {
  reglas: ReglasDelProyecto;
  modo: Modo;
  /** El proyecto no tiene aislamiento. */
  abierto: boolean;
};

/** Así empieza cada hilo del proyecto. Acceso completo se confirma aparte. */
export function CuandoPreguntan({ reglas, modo, abierto }: Props) {
  const [avisando, setAvisando] = useState(false);
  const libre = modo === "SinFreno";
  return (
    <Tarjeta titulo={t.cuando} className="recorre">
      {avisando ? (
        <div className="casilla pregunta-seguro" role="alertdialog" aria-label={t.libreSeguro}>
          <strong>{t.libreSeguro}</strong>
          <p>{t.libreAviso}</p>
          {abierto && <p role="alert">{t.libreAbierto}</p>}
          <div>
            <Boton variante="grana" aria-disabled={reglas.ocupado} onClick={() => void reglas.cambiarModo("SinFreno").then((bien) => bien && setAvisando(false))}>
              {t.libreSi}
            </Boton>
            <Boton autoFocus onClick={() => setAvisando(false)}>
              {t.libreNo}
            </Boton>
          </div>
        </div>
      ) : (
        <Radios etiqueta={t.cuando} nombre="cuando" valor={modo} opciones={MODOS} disabled={reglas.ocupado} alElegir={(m) => (m === "SinFreno" ? setAvisando(true) : void reglas.cambiarModo(m))} />
      )}
      {libre && abierto && <p role="status">{t.libreAbierto}</p>}
    </Tarjeta>
  );
}

/** El filtro de Malacate: no se apaga. */
export function SiemprePreguntan() {
  const [todas, setTodas] = useState(false);
  return (
    <Tarjeta
      className="recorre"
      titulo={
        <>
          <Lock size={16} aria-hidden="true" /> {t.siempre}
        </>
      }
      pie={
        <button type="button" className="enlace" aria-expanded={todas} onClick={() => setTodas(!todas)}>
          {todas ? t.menos : t.verTodas(t.lista.length)} <ChevronRight size={16} aria-hidden="true" />
        </button>
      }
    >
      {todas ? (
        <>
          <ul className="permisos-fijas">
            {t.lista.map((algo) => (
              <li key={algo}>{algo}</li>
            ))}
          </ul>
          <p className="apoyo">{t.fija}</p>
        </>
      ) : (
        <p>{t.enCorto}</p>
      )}
    </Tarjeta>
  );
}
