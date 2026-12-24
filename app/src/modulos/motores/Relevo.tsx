import { ArrowDown, ArrowUp, ShieldCheck } from "lucide-react";
import { useState } from "react";
import type { Ia, Proyecto, Reglas } from "../../contratos";
import type { Motor, Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { usable } from "./motores";
import "./motores.css";

const t = textos.relevo;

type Props = { puente: Puente; proyecto: Proyecto; motores: Motor[] | null; alGuardado: (proyecto: Proyecto) => void };

export function Relevo({ puente, proyecto, motores, alGuardado }: Props) {
  // Lo que se está guardando. Si falla se descarta y todo vuelve a como estaba.
  const [guardando, setGuardando] = useState<Reglas | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [aviso, setAviso] = useState<string | null>(null);
  const reglas = guardando ?? proyecto.reglas;
  const todas = [...reglas.ias, ...(Object.keys(textos.ias) as Ia[]).filter((ia) => !reglas.ias.includes(ia))];

  async function guardar(cambio: Partial<Reglas>, hecho: string | null = null) {
    // Un cambio a la vez: cada uno parte de lo ya guardado.
    if (guardando) return;
    const nuevas = { ...proyecto.reglas, ...cambio };
    setGuardando(nuevas);
    setError(null);
    setAviso(null);
    try {
      alGuardado(await puente.cambiarReglas(proyecto.id, nuevas));
      setAviso(hecho);
    } catch (e) {
      setError(explicar(e));
    }
    setGuardando(null);
  }

  const mover = (i: number, paso: number) => {
    const ias = [...reglas.ias];
    [ias[i], ias[i + paso]] = [ias[i + paso]!, ias[i]!];
    void guardar({ ias });
  };

  return (
    <section className="relevo" aria-labelledby="relevo-titulo">
      <h2 id="relevo-titulo">{t.titulo(proyecto.nombre)}</h2>
      <p>{t.detalle}</p>
      <ol>
        {todas.map((ia, i) => {
          const nombre = textos.ias[ia];
          const encendida = reglas.ias.includes(ia);
          const motor = motores?.find((m) => m.ia === ia);
          const sirve = !!motor && usable(motor);
          const ultima = encendida && reglas.ias.length === 1;
          return (
            <li key={ia} className={`ia-${ia}`}>
              <span className="relevo-orden">{encendida ? i + 1 : ""}</span>
              <span className="punto" aria-hidden="true" />
              <span className="relevo-nombre">{nombre}</span>
              {encendida && reglas.ias.length > 1 && (
                <>
                  <Boton className="relevo-mover" aria-label={t.subir(nombre)} title={t.subir(nombre)} aria-disabled={i === 0} onClick={() => i > 0 && mover(i, -1)}>
                    <ArrowUp size={14} aria-hidden="true" />
                  </Boton>
                  <Boton
                    className="relevo-mover"
                    aria-label={t.bajar(nombre)}
                    title={t.bajar(nombre)}
                    aria-disabled={i === reglas.ias.length - 1}
                    onClick={() => i < reglas.ias.length - 1 && mover(i, 1)}
                  >
                    <ArrowDown size={14} aria-hidden="true" />
                  </Boton>
                </>
              )}
              <button
                type="button"
                role="switch"
                className="interruptor"
                aria-label={nombre}
                aria-checked={encendida}
                disabled={ultima || (!encendida && !sirve)}
                onClick={() =>
                  void guardar(
                    { ias: encendida ? reglas.ias.filter((x) => x !== ia) : [...reglas.ias, ia] },
                    encendida ? null : t.encendida(nombre),
                  )
                }
              />
              {!sirve && <small>{motor ? (motor.problema ?? textos.motores.noDisponible) : textos.motores.revisando}</small>}
              {ultima && <small>{t.ultima}</small>}
              {!encendida && sirve && <small>{t.alEncender}</small>}
            </li>
          );
        })}
      </ol>
      <p role="status">{aviso}</p>
      {(["solo", "volver", "esperar"] as const).map((clave) => (
        <div className="relevo-opcion" key={clave}>
          <div>
            {t.opciones[clave].nombre}
            <small>{t.opciones[clave].detalle}</small>
          </div>
          <button
            type="button"
            role="switch"
            className="interruptor"
            aria-label={t.opciones[clave].nombre}
            aria-checked={reglas.relevo[clave]}
            onClick={() => void guardar({ relevo: { ...reglas.relevo, [clave]: !reglas.relevo[clave] } })}
          />
        </div>
      ))}
      {error && <p role="alert">{error}</p>}
      <p className="relevo-nunca">
        <ShieldCheck size={15} aria-hidden="true" />
        {t.nunca}
      </p>
    </section>
  );
}
