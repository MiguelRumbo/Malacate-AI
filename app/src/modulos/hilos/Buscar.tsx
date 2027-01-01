import { Folder, GitBranch, MessageSquare, Search, SlidersHorizontal, type LucideIcon } from "lucide-react";
import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import type { Encontrado } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { hace } from "../../ui/hora";
import "./buscar.css";

const t = textos.buscar;
const PAUSA = 250;
const NOMBRES = 8;

/** Un proyecto o un hilo, por su nombre. */
export type Lugar = { clave: string; que: "proyecto" | "hilo" | "pantalla"; nombre: string; detalle: string; alVer: () => void };

const ICONOS: Record<Lugar["que"], LucideIcon> = { proyecto: Folder, hilo: GitBranch, pantalla: SlidersHorizontal };

type Props = {
  puente: Puente;
  lugares: Lugar[];
  /** Cómo se llama ese hilo; `null` si ya no se puede abrir. */
  nombreDe: (hilo: number) => string | null;
  ahora: number;
  alVer: (hilo: number, turno: number) => void;
  alCerrar: () => void;
};

const plano = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

export function Buscar({ puente, lugares, nombreDe, ahora, alVer, alCerrar }: Props) {
  const [que, setQue] = useState("");
  const [dichos, setDichos] = useState<Encontrado[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const caja = useRef<HTMLDivElement>(null);
  const antes = useRef(document.activeElement as HTMLElement | null);
  const pedido = que.trim();
  const sirve = pedido.length >= 2;

  useEffect(() => {
    const volver = antes.current;
    caja.current?.querySelector("input")?.focus();
    return () => volver?.focus();
  }, []);

  useEffect(() => {
    setDichos(null);
    setError(null);
    if (!sirve) return;
    let vivo = true;
    const espera = setTimeout(() => {
      puente.buscar(pedido).then(
        (lista) => vivo && setDichos(lista),
        (e) => vivo && setError(explicar(e)),
      );
    }, PAUSA);
    return () => {
      vivo = false;
      clearTimeout(espera);
    };
  }, [puente, pedido, sirve]);

  const palabras = plano(pedido).split(/\s+/);
  const ir = (accion: () => void) => () => {
    antes.current = null;
    alCerrar();
    accion();
  };
  const suyos = lugares.filter((l) => palabras.every((p) => plano(`${l.nombre} ${l.detalle}`).includes(p)));
  const hilos = suyos.filter((l) => l.que === "hilo").slice(0, NOMBRES);
  const sitios = suyos.filter((l) => l.que !== "hilo").slice(0, NOMBRES);
  const nombres = [...hilos, ...sitios];
  const lugar = (l: Lugar) => {
    const Icono = ICONOS[l.que];
    return (
      <li key={l.clave}>
        <button type="button" className="renglon" onClick={ir(l.alVer)}>
          <Icono size={16} aria-hidden="true" />
          <span className="renglon-texto">
            <span>{visible(l.nombre)}</span>
            <small>{visible(l.detalle)}</small>
          </span>
        </button>
      </li>
    );
  };
  const abribles = (dichos ?? []).flatMap((d) => {
    const nombre = nombreDe(d.hilo);
    return nombre === null ? [] : [{ ...d, nombre }];
  });

  function tecla(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.stopPropagation();
      alCerrar();
      return;
    }
    const todos = [...caja.current!.querySelectorAll<HTMLElement>("input, li button")];
    const en = todos.indexOf(document.activeElement as HTMLElement);
    if (e.key === "Enter" && en === 0) {
      e.preventDefault();
      todos[1]?.click();
    }
    // Es una ventana encima: el foco no se va a lo de atrás.
    const paso = e.key === "ArrowDown" || (e.key === "Tab" && !e.shiftKey) ? 1 : e.key === "ArrowUp" || e.key === "Tab" ? -1 : 0;
    if (!paso) return;
    e.preventDefault();
    todos[(en + paso + todos.length) % todos.length]?.focus();
  }

  const grupo = (titulo: string, hijos: ReactNode) => (
    <section aria-label={titulo}>
      <h2>{titulo}</h2>
      <ul>{hijos}</ul>
    </section>
  );

  return (
    <div className="buscador-fondo" onMouseDown={(e) => e.target === e.currentTarget && alCerrar()}>
      <div ref={caja} className="buscador encima" role="dialog" aria-modal="true" aria-label={t.titulo} onKeyDown={tecla}>
        <label className="buscador-campo">
          <Search size={16} aria-hidden="true" />
          <input type="text" aria-label={t.titulo} placeholder={t.pista} value={que} onChange={(e) => setQue(e.target.value)} spellCheck={false} />
          <small aria-hidden="true">Esc</small>
        </label>
        <div className="buscador-lista">
          {hilos.length > 0 && grupo(t.hilos, hilos.map(lugar))}
          {abribles.length > 0 &&
            grupo(
              t.dichos,
              abribles.map((d, i) => (
                <li key={i}>
                  <button type="button" className={`renglon ${d.quien ? `ia-${d.quien}` : ""}`} onClick={ir(() => alVer(d.hilo, d.turno))}>
                    {d.quien ? <span className="punto" aria-hidden="true" /> : <MessageSquare size={16} aria-hidden="true" />}
                    <span className="renglon-texto">
                      <span>
                        «{visible(d.antes)}
                        <mark>{visible(d.hallado)}</mark>
                        {visible(d.despues)}»
                      </span>
                      <small>{t.quien(d.quien ? textos.ias[d.quien] : t.tu, visible(d.nombre), hace(d.cuando, ahora))}</small>
                    </span>
                  </button>
                </li>
              )),
            )}
          {sitios.length > 0 && grupo(t.ira, sitios.map(lugar))}
        </div>
        {error ? <p role="alert">{error}</p> : sirve && <p role="status">{!dichos ? t.buscando : !nombres.length && !abribles.length ? t.nada : t.enter}</p>}
      </div>
    </div>
  );
}
