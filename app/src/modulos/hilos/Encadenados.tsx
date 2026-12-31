import { useCallback, useEffect, useState } from "react";
import type { Abierto, Encadenado, Tras } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { MarcaEstado } from "../../ui/MarcaEstado";

const t = textos.encadenados;

/** Los que esperan a otros, por proyecto. Se releen cuando algo de eso cambia. */
export function useEncadenados(puente: Puente, proyectos: number[]): Encadenado[] {
  const [lista, setLista] = useState<Record<number, Encadenado[]>>({});
  // Si no se pueden leer, se quedan los de antes.
  const releer = useCallback((proyecto: number) => void puente.encadenados(proyecto).then((l) => setLista((s) => ({ ...s, [proyecto]: l })), () => {}), [puente]);
  const cuales = proyectos.join(",");
  useEffect(
    () =>
      puente.escuchar((aviso) => {
        if (aviso.tipo === "Encadenados") releer(aviso.dato.proyecto);
      }),
    [puente, releer],
  );
  useEffect(() => {
    for (const id of cuales.split(",").filter(Boolean)) releer(Number(id));
  }, [releer, cuales]);
  return Object.values(lista).flat();
}

const enFila = (nombres: string[]) => nombres.join(" y ");

/** A quién espera, o por qué no va a empezar solo. */
export function dichoDe(e: Encadenado, nombreDe: (tras: Tras) => string): string {
  const { parado } = e;
  if (!parado) return t.despues(enFila(e.tras.map(nombreDe)));
  if (parado.tipo === "SeDetuvo") return t.seDetuvo(nombreDe({ tipo: "Hilo", dato: parado.dato }));
  if (parado.tipo === "SeFue") return t.seFue;
  if (parado.tipo === "Choca") return t.choca(parado.dato.map(visible).join(", "));
  if (parado.tipo === "Detenido") return t.detenido;
  return t.fallo(visible(parado.dato));
}

type Props = {
  puente: Puente;
  lista: Encadenado[];
  nombreDe: (tras: Tras) => string;
  alAbierto: (abierto: Abierto) => void;
};

export function Encadenados({ puente, lista, nombreDe, alAbierto }: Props) {
  const [ocupado, setOcupado] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function hacer(id: number, que: () => Promise<Abierto | void>) {
    setOcupado(id);
    setError(null);
    try {
      const abierto = await que();
      if (abierto) alAbierto(abierto);
    } catch (e) {
      setError(explicar(e));
    }
    setOcupado(null);
  }

  if (!lista.length) return null;
  return (
    <>
      <ul className="encadenados" aria-label={t.titulo}>
        {lista.map((e) => {
          const nombre = visible(e.titulo);
          return (
            <li key={e.id}>
              <div>
                <strong title={visible(e.objetivo)}>{nombre}</strong>
                <span className={`proyectos-estado ${e.parado ? "detenido" : "pausa"}`}>
                  <MarcaEstado marca={e.parado ? "detenido" : "pausa"} />
                  <span>{dichoDe(e, nombreDe)}</span>
                </span>
              </div>
              <div>
                <Boton aria-label={t.abrirYa(nombre)} title={t.abrirYaDetalle} disabled={ocupado !== null} onClick={() => void hacer(e.id, () => puente.abrirEncadenado(e.id))}>
                  {ocupado === e.id ? textos.abrirHilo.abriendo : t.abrir}
                </Boton>
                <Boton aria-label={t.quitarlo(nombre)} disabled={ocupado !== null} onClick={() => void hacer(e.id, () => puente.quitarEncadenado(e.id))}>
                  {t.quitar}
                </Boton>
              </div>
            </li>
          );
        })}
      </ul>
      {error && <p role="alert">{error}</p>}
    </>
  );
}
