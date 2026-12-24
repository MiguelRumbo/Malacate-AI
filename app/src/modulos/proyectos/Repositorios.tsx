import { useState } from "react";
import type { Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";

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
    <details className="repositorios" open={porSumar !== null || undefined}>
      <summary>{t.titulo(proyecto.otros.length + 1)}</summary>
      <p>{t.detalle}</p>
      <ul>
        <li>
          <code>{visible(proyecto.carpeta)}</code> <small>{t.principal}</small>
        </li>
        {proyecto.otros.map((carpeta) => (
          <li key={carpeta}>
            <code>{visible(carpeta)}</code>
            <Boton aria-label={`${t.quitar}: ${visible(carpeta)}`} title={t.quitarDetalle} onClick={() => void hacer(async () => alGuardado(await puente.quitarRepositorio(proyecto.id, carpeta)))}>
              {t.quitar}
            </Boton>
          </li>
        ))}
      </ul>
      {porSumar ? (
        <div className="repositorios-nuevo">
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
      ) : (
        <Boton onClick={() => void hacer(async () => setPorSumar(await puente.elegirCarpeta()))}>{t.agregar}</Boton>
      )}
      {error && <p role="alert">{error}</p>}
    </details>
  );
}
