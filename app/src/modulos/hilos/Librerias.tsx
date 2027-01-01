import { useEffect, useState } from "react";
import type { Hilo, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";

const t = textos.librerias;

/** Las copias nacen sin lo que Git ignora. La instala la persona, en su Terminal: ahí sí hay internet. Se usa con `key` del hilo. */
export function Librerias({ puente, hilo, proyecto, conTerminal, alVerTerminal, alGuardado }: { puente: Puente; hilo: Hilo; proyecto: Proyecto; conTerminal: boolean; alVerTerminal: () => void; alGuardado: (proyecto: Proyecto) => void }) {
  const [orden, setOrden] = useState<string | null>(null);
  const [corriendo, setCorriendo] = useState(false);
  const [siempre, setSiempre] = useState(false);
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

  /** La misma que se ofrece al abrir un hilo: esa sí corre con los límites de la IA. */
  async function cadaVez() {
    setError(null);
    try {
      const sugerida = (await puente.sugerirPreparar(proyecto.id)) ?? orden!;
      alGuardado(await puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, preparar: sugerida }));
      setSiempre(true);
    } catch (e) {
      setError(explicar(e));
    }
  }

  if (!orden) return null;
  return (
    <section className="vidrio medio hilo-casi" aria-label={t.faltan}>
      <div className="renglon-texto">
        <strong role="status">{corriendo ? t.corriendo : t.faltan}</strong>
        <small>
          {siempre ? textos.preparar.yaSiempre : corriendo ? t.porQue : conTerminal ? t.porQue : t.aMano} {!conTerminal && <code>{orden}</code>}
        </small>
        {error && <p role="alert">{error}</p>}
      </div>
      {!corriendo && conTerminal && (
        <Boton title={t.detalle(orden)} onClick={() => void instalar()}>
          {t.instalar}
        </Boton>
      )}
      {corriendo && !proyecto.reglas.preparar && <Boton onClick={() => void cadaVez()}>{textos.preparar.siempre}</Boton>}
    </section>
  );
}
