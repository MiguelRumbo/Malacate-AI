import { useEffect, useState } from "react";
import type { Hilo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";

const t = textos.librerias;

/** Las copias nacen sin lo que Git ignora. La instala la persona, en su Terminal: ahí sí hay internet. Se usa con `key` del hilo. */
export function Librerias({ puente, hilo, conTerminal, alVerTerminal }: { puente: Puente; hilo: Hilo; conTerminal: boolean; alVerTerminal: () => void }) {
  const [orden, setOrden] = useState<string | null>(null);
  const [corriendo, setCorriendo] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const estado = hilo.estado.tipo;

  useEffect(() => {
    let vivo = true;
    puente.entorno(hilo.id).then((e) => vivo && setOrden(e.instalar), () => {});
    return () => void (vivo = false);
  }, [puente, hilo.id, estado]);

  async function instalar() {
    setError(null);
    setCorriendo(true);
    try {
      await puente.abrirTerminal(hilo.id, { columnas: 80, filas: 24 });
      await puente.escribirTerminal(hilo.id, `${orden}\r`);
      alVerTerminal();
    } catch (e) {
      setCorriendo(false);
      setError(explicar(e));
    }
  }

  if (!orden) return null;
  return (
    <div className="app-librerias">
      <p role="status">{corriendo ? t.corriendo : t.faltan}</p>
      {!corriendo &&
        (conTerminal ? (
          <Boton title={t.detalle(orden)} onClick={() => void instalar()}>
            {t.instalar}
          </Boton>
        ) : (
          <small>
            {t.aMano} <code>{orden}</code>
          </small>
        ))}
      {error && <p role="alert">{error}</p>}
    </div>
  );
}
