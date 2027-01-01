import { Play } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { Comparacion, Ensayo, Ia, Modo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";
import { Pantalla } from "../../ui/Pantalla";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";

const t = textos.ensayo;

type Props = {
  puente: Puente;
  proyecto: number;
  ensayo: Ensayo;
  /** Las que pueden trabajar ahora con ese modo. */
  ias: Ia[];
  modo: Modo;
  alComparar: (comparacion: Comparacion) => void;
  alCancelar: () => void;
};

/** La misma tarea dos veces, con la regla y sin ella. */
export function Ensayar({ puente, proyecto, ensayo, ias, modo, alComparar, alCancelar }: Props) {
  const [objetivo, setObjetivo] = useState("");
  const [elegida, setElegida] = useState<Ia | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const ia = elegida && ias.includes(elegida) ? elegida : (ias[0] ?? null);

  async function empezar(e: FormEvent) {
    e.preventDefault();
    if (!ia || !objetivo.trim() || ocupado) return;
    setOcupado(true);
    setError(null);
    const quien = { ia, modelo: null, esfuerzo: null };
    const titulo = t.nombre(objetivo.trim().split("\n")[0]!.slice(0, 50));
    try {
      alComparar(await puente.comparar(proyecto, { titulo, objetivo, repositorio: null, ias: [quien, quien], modo, tarea: "Implementar", ensaya: ensayo }));
    } catch (fallo) {
      setError(explicar(fallo));
      setOcupado(false);
    }
  }

  return (
    <form onSubmit={(e) => void empezar(e)}>
      <Pantalla
        sobre={t.titulo}
        dato={t.objetivo}
        detalle={t.detalle}
      >
        <Tarjeta
          vidrio="denso"
          pie={
            <>
              <Boton type="submit" variante="principal" disabled={!ia || !objetivo.trim() || ocupado}>
                <Play size={16} aria-hidden="true" /> {ocupado ? textos.abrirHilo.abriendo : t.empezar}
              </Boton>
              <Boton onClick={alCancelar}>{textos.proyectos.cancelar}</Boton>
            </>
          }
        >
          <div className="formulario">
            <p>
              {t.regla} <q>{visible(ensayo.regla)}</q>
            </p>
            <textarea className="entrada" autoFocus rows={5} aria-label={t.objetivo} value={objetivo} placeholder={t.ejemplo} onChange={(e) => setObjetivo(e.target.value)} />
            {ia ? (
              <Renglon nombre={t.quien} detalle={t.cuesta}>
                <Menu etiqueta={t.quien} valor={ia} opciones={ias.map((una) => ({ id: una, nombre: textos.ias[una], ia: una }))} alElegir={(una) => setElegida(una as Ia)} />
              </Renglon>
            ) : (
              <p className="apoyo">{textos.proyectos.sinIa}</p>
            )}
            {error && <p role="alert">{error}</p>}
          </div>
        </Tarjeta>
      </Pantalla>
    </form>
  );
}
