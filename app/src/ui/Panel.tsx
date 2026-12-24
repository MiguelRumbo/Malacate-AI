import { Maximize2, Minimize2, X } from "lucide-react";
import { useId, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactNode } from "react";
import { textos } from "../textos/es";
import { Boton } from "./Boton";
import { recordado, recordar } from "./recordar";
import "./Panel.css";

const t = textos.panel;
const ANCHO = 432;
const MINIMO = 328;
const PASO = 24;

type Props<T extends string> = {
  /** Con qué nombre se recuerda su ancho. */
  clave: string;
  pestanas: readonly { id: T; nombre: string; cuenta?: number | null }[];
  valor: T;
  alElegir: (id: T) => void;
  ampliado: boolean;
  alAmpliar: () => void;
  alCerrar: () => void;
  children: ReactNode;
};

const maximo = () => Math.max(MINIMO, Math.floor(window.innerWidth / 2));
const dentro = (ancho: number) => Math.min(maximo(), Math.max(MINIMO, Math.round(ancho)));

/** Panel de la derecha con pestañas. Se usa con `key` de la clave. */
export function Panel<T extends string>({ clave, pestanas, valor, alElegir, ampliado, alAmpliar, alCerrar, children }: Props<T>) {
  const id = useId();
  const [ancho, setAncho] = useState(() => {
    const suyo = recordado(`panel.${clave}`);
    return dentro(typeof suyo === "number" ? suyo : ANCHO);
  });
  const arrastre = useRef<{ x: number; ancho: number } | null>(null);
  const lista = useRef<HTMLDivElement>(null);

  function medir(nuevo: number, guardar = true) {
    const suyo = dentro(nuevo);
    setAncho(suyo);
    if (guardar) recordar(`panel.${clave}`, suyo);
  }

  function alArrastrar(e: PointerEvent) {
    if (arrastre.current) medir(arrastre.current.ancho + arrastre.current.x - e.clientX, false);
  }

  function alSoltar() {
    if (arrastre.current) recordar(`panel.${clave}`, ancho);
    arrastre.current = null;
  }

  function alMover(e: KeyboardEvent) {
    const cambio = { ArrowLeft: PASO, ArrowRight: -PASO }[e.key];
    if (!cambio) return;
    e.preventDefault();
    medir(ancho + cambio);
  }

  function alRecorrer(e: KeyboardEvent) {
    const lugar = pestanas.findIndex((p) => p.id === valor);
    const nuevo = { ArrowRight: lugar + 1, ArrowLeft: lugar - 1, Home: 0, End: pestanas.length - 1 }[e.key];
    if (nuevo === undefined) return;
    e.preventDefault();
    const cual = (nuevo + pestanas.length) % pestanas.length;
    alElegir(pestanas[cual]!.id);
    lista.current?.querySelectorAll("button")[cual]?.focus();
  }

  return (
    <aside className={`panel ${ampliado ? "ampliado" : ""}`} aria-label={t.titulo} style={ampliado ? undefined : { width: ancho }}>
      {!ampliado && (
        <div
          className="panel-borde"
          role="separator"
          tabIndex={0}
          aria-orientation="vertical"
          aria-label={t.ancho}
          aria-valuenow={ancho}
          aria-valuemin={MINIMO}
          aria-valuemax={maximo()}
          title={t.anchoDetalle}
          onKeyDown={alMover}
          onDoubleClick={() => medir(ANCHO)}
          onPointerDown={(e) => {
            e.currentTarget.setPointerCapture(e.pointerId);
            arrastre.current = { x: e.clientX, ancho };
          }}
          onPointerMove={alArrastrar}
          onPointerUp={alSoltar}
          onPointerCancel={alSoltar}
        />
      )}
      <div className="panel-cabecera">
        <div className="panel-pestanas" role="tablist" aria-label={t.pestanas} ref={lista} onKeyDown={alRecorrer}>
          {pestanas.map((p, i) => (
            <button
              key={p.id}
              type="button"
              role="tab"
              id={`${id}-${p.id}`}
              aria-selected={p.id === valor}
              aria-controls={`${id}-hoja`}
              aria-keyshortcuts={`Alt+${i + 1}`}
              tabIndex={p.id === valor ? 0 : -1}
              onClick={() => alElegir(p.id)}
            >
              {p.nombre}
              {!!p.cuenta && <span> {p.cuenta}</span>}
            </button>
          ))}
        </div>
        <Boton className="panel-boton" aria-label={ampliado ? t.reducir : t.ampliar} title={ampliado ? t.reducir : t.ampliar} onClick={alAmpliar}>
          {ampliado ? <Minimize2 size={14} aria-hidden="true" /> : <Maximize2 size={14} aria-hidden="true" />}
        </Boton>
        <Boton className="panel-boton" aria-label={t.ocultar} title={t.ocultar} onClick={alCerrar}>
          <X size={16} aria-hidden="true" />
        </Boton>
      </div>
      <div className="panel-hoja" role="tabpanel" id={`${id}-hoja`} aria-labelledby={`${id}-${valor}`} key={valor}>
        {children}
      </div>
    </aside>
  );
}
