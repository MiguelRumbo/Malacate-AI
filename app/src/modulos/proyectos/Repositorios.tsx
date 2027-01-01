import { Plus } from "lucide-react";
import { useState } from "react";
import type { Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";

const t = textos.repositorios;

/** Las carpetas del proyecto. Se usa con `key` del proyecto. */
export function Repositorios({ puente, proyecto, alGuardado }: { puente: Puente; proyecto: Proyecto; alGuardado: (proyecto: Proyecto) => void }) {
  const [porSumar, setPorSumar] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);

  async function hacer(que: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await que();
    } catch (e) {
      setError(explicar(e));
    }
    setOcupado(false);
  }

  return (
    <Tarjeta
      vidrio="denso"
      pie={
        porSumar === null && (
          <Boton onClick={() => void hacer(async () => setPorSumar(await puente.elegirCarpeta()))}>
            <Plus size={16} aria-hidden="true" /> {t.agregar}
          </Boton>
        )
      }
    >
      <div className="lista">
        <Renglon nombre={<code>{visible(proyecto.carpeta)}</code>} detalle={t.principal} />
        {proyecto.otros.map((carpeta) => (
          <Renglon key={carpeta} nombre={<code>{visible(carpeta)}</code>}>
            <Boton aria-label={`${t.quitar}: ${visible(carpeta)}`} title={t.quitarDetalle} onClick={() => void hacer(async () => alGuardado(await puente.quitarRepositorio(proyecto.id, carpeta)))}>
              {t.quitar}
            </Boton>
          </Renglon>
        ))}
      </div>
      {porSumar && (
        <div className="casilla pregunta-seguro">
          <code>{visible(porSumar)}</code>
          <p>{t.confianza(proyecto.nombre)}</p>
          <div>
            <Boton
              variante="principal"
              disabled={ocupado}
              onClick={() =>
                void hacer(async () => {
                  alGuardado(await puente.agregarRepositorio(proyecto.id));
                  setPorSumar(null);
                })
              }
            >
              {t.confirmar}
            </Boton>
            <Boton onClick={() => setPorSumar(null)}>{textos.proyectos.cancelar}</Boton>
          </div>
        </div>
      )}
      {error && <p role="alert">{error}</p>}
    </Tarjeta>
  );
}
