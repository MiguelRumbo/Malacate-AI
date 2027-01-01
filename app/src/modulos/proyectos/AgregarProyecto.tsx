import { ChevronRight, Folder } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { Ia, Proyecto } from "../../contratos";
import type { Motor, Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { FiguraIa } from "../../ui/FiguraAgente";
import { Pantalla } from "../../ui/Pantalla";
import { Tarjeta } from "../../ui/Tarjeta";
import "./proyectos.css";

const t = textos.proyectos;

type Props = {
  puente: Puente;
  /** `null` mientras se revisan. */
  motores: Motor[] | null;
  /** Las que se pueden usar. */
  ias: Ia[];
  alRevisar: () => void;
  alVerGuia: () => void;
  alAgregado: (proyecto: Proyecto) => void;
  /** `null`: es el primero, no hay a dónde volver. */
  alCancelar: (() => void) | null;
};

/** Elegir la carpeta y confiar en ella. Sirve igual para el primero que para los demás. */
export function AgregarProyecto({ puente, motores, ias, alRevisar, alVerGuia, alAgregado, alCancelar }: Props) {
  const [carpeta, setCarpeta] = useState<string | null>(null);
  const [nombre, setNombre] = useState("");
  const [elegida, setElegida] = useState<Ia | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const ia = elegida && ias.includes(elegida) ? elegida : (ias[0] ?? null);

  async function elegir() {
    setError(null);
    try {
      const nueva = await puente.elegirCarpeta();
      if (nueva === null) return;
      setCarpeta(nueva);
      setNombre(nueva.split(/[\\/]/).filter(Boolean).at(-1) ?? "");
    } catch (e) {
      setError(explicar(e));
    }
  }

  async function registrar(e: FormEvent) {
    e.preventDefault();
    if (ocupado || !carpeta || !nombre.trim() || !ia) return;
    setOcupado(true);
    setError(null);
    try {
      alAgregado(await puente.registrarProyecto(nombre.trim(), ia));
    } catch (fallo) {
      setError(explicar(fallo));
      setOcupado(false);
    }
  }

  return (
    <Pantalla sobre={alCancelar ? t.agregar : t.bienvenido} dato={carpeta ? t.confias : t.vacio.titulo} detalle={t.vacio.detalle} acciones={alCancelar && <Boton onClick={alCancelar}>{t.cancelar}</Boton>}>
      <form className="primera" aria-label={t.agregar} onSubmit={(e) => void registrar(e)}>
        <Tarjeta vidrio="denso">
          {carpeta ? (
            <>
              <div className="renglon casilla">
                <Folder size={24} aria-hidden="true" />
                <div className="renglon-texto">
                  <input className="entrada" type="text" aria-label={t.nombre} value={nombre} onChange={(e) => setNombre(e.target.value)} />
                  <small>{visible(carpeta)}</small>
                </div>
                <Boton onClick={() => void elegir()}>{t.otraCarpeta}</Boton>
              </div>
              <p>{t.confianza}</p>
              <div>
                <Boton type="submit" variante="principal" disabled={ocupado || !nombre.trim() || !ia}>
                  {t.confio}
                </Boton>
              </div>
            </>
          ) : (
            <div>
              <Boton variante="principal" onClick={() => void elegir()}>
                <Folder size={16} aria-hidden="true" /> {t.elegirCarpeta}
              </Boton>
            </div>
          )}
          {error && <p role="alert">{error}</p>}
        </Tarjeta>
        <Tarjeta
          titulo={!motores ? textos.motores.revisando : ias.length ? t.yaPuedes(ias.length) : t.sinIa}
          nota={ia && t.empiezas(textos.ias[ia])}
          aparte={
            <button type="button" className="enlace" onClick={alVerGuia}>
              {t.instalarOtra} <ChevronRight size={16} aria-hidden="true" />
            </button>
          }
        >
          <div className="primera-ias" role="radiogroup" aria-label={t.ia}>
            {(motores ?? []).map((m) => {
              const lista = ias.includes(m.ia);
              return (
                <label key={m.ia}>
                  <input className="solo-lectores" type="radio" name="ia" disabled={!lista} checked={m.ia === ia} onChange={() => setElegida(m.ia)} />
                  <FiguraIa ia={m.ia} marca={lista ? "sinVer" : "quieto"} />
                  <strong>{textos.ias[m.ia]}</strong>
                  <small>{lista ? t.lista : (m.problema ?? t.sinInstalar)}</small>
                </label>
              );
            })}
          </div>
          {motores && !ias.length && (
            <div>
              <Boton onClick={alRevisar}>{t.revisar}</Boton>
            </div>
          )}
        </Tarjeta>
      </form>
    </Pantalla>
  );
}
