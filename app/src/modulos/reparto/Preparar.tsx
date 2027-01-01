import { useEffect, useState } from "react";
import type { Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";

const t = textos.preparar;

type Props = { puente: Puente; proyecto: Proyecto; alGuardado: (proyecto: Proyecto) => void };

/** El comando que deja lista la copia de cada hilo nuevo. Se usa con `key` del proyecto. */
export function Preparar({ puente, proyecto, alGuardado }: Props) {
  const puesto = proyecto.reglas.preparar;
  const [orden, setOrden] = useState(puesto);
  const [sugerida, setSugerida] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    // Sin sugerencia se escribe a mano.
    void puente.sugerirPreparar(proyecto.id).then(setSugerida, () => {});
  }, [puente, proyecto.id]);

  async function guardar() {
    setOcupado(true);
    setError(null);
    try {
      alGuardado(await puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, preparar: orden.trim() }));
      setOrden(orden.trim());
    } catch (e) {
      setError(explicar(e));
    }
    setOcupado(false);
  }

  return (
    <div className="campo">
      <label className="campo" htmlFor="preparar-orden">
        {t.titulo}
      </label>
      <div className="preparar">
        <input id="preparar-orden" type="text" className="mono" maxLength={500} value={orden} placeholder={t.vacio} spellCheck={false} onChange={(e) => setOrden(e.target.value)} />
        {orden.trim() !== puesto && (
          <Boton disabled={ocupado} onClick={() => void guardar()}>
            {t.guardar}
          </Boton>
        )}
        {sugerida && orden.trim() !== sugerida && <Boton onClick={() => setOrden(sugerida)}>{t.usar(visible(sugerida))}</Boton>}
      </div>
      <small>{t.detalle}</small>
      {error && <p role="alert">{error}</p>}
    </div>
  );
}
