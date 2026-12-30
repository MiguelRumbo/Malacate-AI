import { useState } from "react";
import type { ErrorAgenda, Hilo, Vigia } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Interruptor } from "../../ui/Interruptor";
import "./vigilar.css";

const t = textos.vigia;

type Props = {
  puente: Puente;
  /** El que trabaja en la rama de ese pull request. */
  hilo: Hilo;
  nombre: string;
  numero: number;
  /** Lo que ese hilo tiene encargado ahora. */
  vigia: Vigia | undefined;
};

/** Encarga un pull request al hilo que lo hizo. */
export function Vigilar({ puente, hilo, nombre, numero, vigia }: Props) {
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const encendido = vigia?.numero === numero;

  async function cambiar() {
    setOcupado(true);
    setError(null);
    try {
      if (encendido) await puente.soltarPull(hilo.id);
      else await puente.encargarPull(hilo.proyecto, hilo.id, numero);
    } catch (e) {
      const cual = e as ErrorAgenda;
      setError(cual.tipo === "NoEsSuyo" || cual.tipo === "Apagada" ? t.errores[cual.tipo] : cual.tipo === "GitHub" ? t.errores.GitHub : explicar(e));
    }
    setOcupado(false);
  }

  return (
    <section className="vigilar" aria-label={t.titulo}>
      <div>
        <span>{t.titulo}</span>
        <small>{encendido ? (vigia.problema ? t.sinMirar : t.estado[vigia.estado](vigia.veces)) : t.detalle(nombre)}</small>
        {error && <p role="alert">{error}</p>}
      </div>
      <Interruptor etiqueta={t.titulo} encendido={encendido} disabled={ocupado} alCambiar={() => void cambiar()} />
    </section>
  );
}
