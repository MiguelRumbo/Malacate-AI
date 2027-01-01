import { Plus } from "lucide-react";
import { useState } from "react";
import type { Ia, Proyecto, Reglas } from "../../contratos";
import type { Motor, Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Interruptor } from "../../ui/Interruptor";
import { Menu } from "../../ui/Menu";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { usable } from "./eleccion";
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

  /** «Seguir solo» ya no es un ajuste: solo se enseña donde la persona lo apagó, para que pueda volver a encenderlo. */
  const claves = (["solo", "volver", "esperar"] as const).filter((clave) => clave !== "esperar" || !proyecto.reglas.relevo.esperar);
  const fuera = todas.filter((ia) => !reglas.ias.includes(ia));
  const sirve = (ia: Ia) => {
    const motor = motores?.find((m) => m.ia === ia);
    return !!motor && usable(motor);
  };
  return (
    <Tarjeta titulo={t.titulo} className="relevo" pie={<small>{t.nunca}</small>}>
      <ol className="fichas" aria-label={t.orden}>
        {reglas.ias.map((ia, i) => {
          const nombre = textos.ias[ia];
          return (
            <li key={ia} className={`ia-${ia}`}>
              <Menu
                etiqueta={t.lugar(nombre, i + 1)}
                rotulo={nombre}
                icono={<span className="punto" aria-hidden="true" />}
                valor=""
                opciones={[
                  { id: "subir", nombre: t.antes, apagada: i === 0 },
                  { id: "bajar", nombre: t.despues, apagada: i === reglas.ias.length - 1 },
                  { id: "quitar", nombre: t.quitar, detalle: reglas.ias.length === 1 ? t.ultima : t.nunca, apagada: reglas.ias.length === 1 },
                ]}
                alElegir={(que) => (que === "quitar" ? void guardar({ ias: reglas.ias.filter((x) => x !== ia) }) : mover(i, que === "subir" ? -1 : 1))}
              />
              {!sirve(ia) && motores && <small>{motores.find((m) => m.ia === ia)?.problema ?? textos.motores.noDisponible}</small>}
            </li>
          );
        })}
        {fuera.length > 0 && (
          <li>
            <Menu
              etiqueta={t.agregar}
              rotulo={t.agregar}
              icono={<Plus size={16} aria-hidden="true" />}
              valor=""
              opciones={fuera.map((ia) => ({ id: ia, nombre: textos.ias[ia], ia, detalle: sirve(ia) ? t.alEncender : textos.motores.noDisponible, apagada: !sirve(ia) }))}
              alElegir={(ia) => void guardar({ ias: [...reglas.ias, ia as Ia] }, t.encendida(textos.ias[ia as Ia]))}
            />
          </li>
        )}
      </ol>
      {aviso && (
        <small role="status" className="relevo-aviso">
          {aviso}
        </small>
      )}
      {error && <p role="alert">{error}</p>}
      <div className="lista">
        {claves.map((clave) => (
          <Renglon key={clave} nombre={t.opciones[clave].nombre} detalle={clave === "esperar" ? t.opciones[clave].detalle : undefined}>
            <Interruptor etiqueta={t.opciones[clave].nombre} encendido={reglas.relevo[clave]} alCambiar={() => void guardar({ relevo: { ...reglas.relevo, [clave]: !reglas.relevo[clave] } })} />
          </Renglon>
        ))}
      </div>
    </Tarjeta>
  );
}
