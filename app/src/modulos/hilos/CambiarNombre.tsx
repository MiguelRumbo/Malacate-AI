import { useState, type FormEvent } from "react";
import type { Hilo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";

const t = textos.vistaHilo;

/** El nombre es de la persona: no cambia la rama ni la carpeta. */
export function CambiarNombre({ puente, hilo, nombre, alCerrar }: { puente: Puente; hilo: Hilo; nombre: string; alCerrar: () => void }) {
  const [texto, setTexto] = useState(nombre);
  const [error, setError] = useState<string | null>(null);

  function guardar(e: FormEvent) {
    e.preventDefault();
    void puente.nombrarHilo(hilo.id, texto.trim()).then(alCerrar, (fallo) => setError(explicar(fallo)));
  }

  return (
    <form
      className="vidrio denso hilo-nombrar"
      onSubmit={guardar}
      onKeyDown={(e) => {
        if (e.key === "Escape") alCerrar();
      }}
    >
      <input className="entrada" type="text" aria-label={t.cambiarNombre} autoFocus maxLength={120} value={texto} onFocus={(e) => e.target.select()} onChange={(e) => setTexto(e.target.value)} />
      <Boton type="submit" variante="principal" disabled={!texto.trim()}>
        {t.guardarNombre}
      </Boton>
      <Boton onClick={alCerrar}>{textos.agentes.cancelar}</Boton>
      {error && <p role="alert">{error}</p>}
    </form>
  );
}
