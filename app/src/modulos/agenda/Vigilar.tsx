import { useState } from "react";
import type { ErrorAgenda, Hilo, Vigia } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Interruptor } from "../../ui/Interruptor";
import { Renglon } from "../../ui/Tarjeta";

const t = textos.vigia;

type Props = {
  puente: Puente;
  /** El que trabaja en la rama de ese pull request. */
  hilo: Hilo;
  numero: number;
  /** Lo que ese hilo tiene encargado ahora. */
  vigia: Vigia | undefined;
};

/** Encarga un pull request al hilo que lo hizo. */
export function Vigilar({ puente, hilo, numero, vigia }: Props) {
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
    <>
      <Renglon nombre={t.titulo} detalle={<span title={t.explica}>{encendido ? (vigia.problema ? t.sinMirar : t.estado[vigia.estado](vigia.veces)) : t.detalle}</span>}>
        <Interruptor etiqueta={t.titulo} encendido={encendido} disabled={ocupado} alCambiar={() => void cambiar()} />
      </Renglon>
      {error && <p role="alert">{error}</p>}
    </>
  );
}
