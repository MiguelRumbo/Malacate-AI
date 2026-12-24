import { useState } from "react";
import type { Hilo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";

const t = textos.acciones;
type Accion = "pausar" | "archivar" | "borrar" | "restaurar" | "vaciar";

function posibles({ situacion, estado }: Hilo): Accion[] {
  if (situacion === "EnPapelera") return ["restaurar", "vaciar"];
  if (estado.tipo !== "Listo" && estado.tipo !== "Interrumpido") return ["pausar"];
  return situacion === "Archivado" ? ["restaurar", "borrar"] : ["archivar", "borrar"];
}

/** Lo que se puede hacer con un hilo, con su efecto al lado. */
export function Acciones({ puente, hilo, nombre, alHecho }: { puente: Puente; hilo: Hilo; nombre: string; alHecho: () => void }) {
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);
  /** Lo que se perdería. `cambios` es `null` si no se pudo contar. */
  const [confirma, setConfirma] = useState<{ cambios: number | null } | null>(null);

  async function hacer(tarea: () => Promise<unknown>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await tarea();
    } catch (e) {
      setError(explicar(e));
    }
    setOcupado(false);
  }

  const contar = () =>
    hacer(async () => {
      const cambios = await puente.entorno(hilo.id).then((e) => e.git?.cambios ?? null, () => null);
      setConfirma({ cambios });
    });
  const tareas: Record<Exclude<Accion, "vaciar">, (id: number) => Promise<void>> = {
    pausar: puente.detener,
    archivar: puente.archivarHilo,
    borrar: puente.borrarHilo,
    restaurar: puente.restaurarHilo,
  };

  if (confirma)
    return (
      <div className="acciones" role="group" aria-label={t.vaciar.pregunta(nombre)}>
        <p>
          <strong>{t.vaciar.pregunta(nombre)}</strong> {t.vaciar.pierde(confirma.cambios)}
        </p>
        <div className="campo-acciones">
          <Boton autoFocus onClick={() => setConfirma(null)}>
            {t.vaciar.no}
          </Boton>
          <Boton aria-disabled={ocupado} onClick={() => void hacer(() => puente.vaciarHilo(hilo.id).then(alHecho))}>
            {t.vaciar.si}
          </Boton>
        </div>
        {error && <p role="alert">{error}</p>}
      </div>
    );
  return (
    <div className="acciones">
      {posibles(hilo).map((a) => (
        <div key={a}>
          <Boton
            aria-label={`${t[a].nombre}: ${nombre}`}
            aria-disabled={ocupado}
            onClick={() => void (a === "vaciar" ? contar() : hacer(() => tareas[a](hilo.id).then(alHecho)))}
          >
            {t[a].nombre}
          </Boton>
          <small>{t[a].efecto}</small>
        </div>
      ))}
      {error && <p role="alert">{error}</p>}
    </div>
  );
}
