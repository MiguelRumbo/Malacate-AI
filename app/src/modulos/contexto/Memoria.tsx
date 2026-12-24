import { Pencil, Search, Trash2 } from "lucide-react";
import { useCallback, useEffect, useRef, useState, type FormEvent } from "react";
import type { Decision, Ensayo, Proyecto, Recuerdo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Propuestos } from "./Propuestos";
import "./memoria.css";

const t = textos.memoria;

/** Con menos, se ven de un vistazo. */
const MUCHAS = 5;
const sinAcentos = (texto: string) =>
  texto
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase();

export type PropsMemoria = {
  puente: Puente;
  proyecto: Proyecto;
  /** Lo que las IAs proponen recordar. */
  recuerdos: Recuerdo[];
  releer: () => Promise<void>;
  nombreDe: (hilo: number) => string | null;
  /** `null`: comparar está apagado. */
  alEnsayar: ((ensayo: Ensayo) => void) | null;
  alVerComparacion: (id: number) => void;
};

/** Se usa con `key` del proyecto. */
export function Memoria({ puente, proyecto, recuerdos, releer, nombreDe, alEnsayar, alVerComparacion }: PropsMemoria) {
  const [busca, setBusca] = useState("");
  const [lista, setLista] = useState<Decision[] | null>(null);
  const [nueva, setNueva] = useState("");
  const [abierta, setAbierta] = useState<{ id: number; como: "editar" | "quitar"; texto: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);

  // Al cerrar la edición o la confirmación, el foco vuelve al botón que la abrió.
  const origen = useRef<string | null>(null);
  const abrir = (como: "editar" | "quitar", d: Decision) => {
    origen.current = `${como}-${d.id}`;
    setAbierta({ id: d.id, como, texto: d.texto });
  };
  useEffect(() => {
    if (!abierta && origen.current) document.querySelector<HTMLElement>(`[data-origen="${origen.current}"]`)?.focus();
  }, [abierta]);

  const decir = useCallback((e: unknown) => {
    const errores: Record<string, string> = t.errores;
    setError(errores[(e as { tipo?: string }).tipo ?? ""] ?? explicar(e));
  }, []);
  const leer = useCallback(() => puente.decisiones(proyecto.id).then(setLista, decir), [puente, proyecto.id, decir]);
  useEffect(() => void leer(), [leer]);

  async function pedir(accion: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await accion();
    } catch (e) {
      decir(e);
      if ((e as { tipo?: string }).tipo === "NoExiste") {
        setAbierta(null);
        await puente.decisiones(proyecto.id).then(setLista, decir);
      }
    }
    setOcupado(false);
  }

  const agregar = (e: FormEvent) => {
    e.preventDefault();
    void pedir(async () => {
      const guardada = await puente.guardarDecision(proyecto.id, nueva);
      setLista((l) => [...(l ?? []), guardada]);
      setNueva("");
    });
  };
  const guardar = (e: FormEvent) => {
    e.preventDefault();
    void pedir(async () => {
      const cambiada = await puente.cambiarDecision(abierta!.id, abierta!.texto);
      setLista((l) => l && l.map((d) => (d.id === cambiada.id ? cambiada : d)));
      setAbierta(null);
    });
  };
  const quitar = (id: number) =>
    void pedir(async () => {
      await puente.quitarDecision(id);
      setLista((l) => l && l.filter((d) => d.id !== id));
      setAbierta(null);
    });

  const todas = lista ?? [];
  const encontradas = todas.filter((d) => sinAcentos(d.texto).includes(sinAcentos(busca.trim())));
  return (
    <div className="memoria">
      <h1>{t.titulo}</h1>
      <p>{t.detalle(proyecto.nombre)}</p>
      <Propuestos
        puente={puente}
        recuerdos={recuerdos}
        nombreDe={nombreDe}
        alEnsayar={alEnsayar}
        alResponder={async (guardada) => {
          if (guardada) setLista((l) => [...(l ?? []), guardada]);
          await releer();
        }}
      />
      <form onSubmit={agregar}>
        <textarea aria-label={t.nueva} placeholder={t.marcador} rows={2} value={nueva} onChange={(e) => setNueva(e.target.value)} />
        <Boton type="submit" variante="principal">
          {t.agregar}
        </Boton>
        {alEnsayar && (
          <Boton disabled={!nueva.trim()} title={textos.ensayo.detalle} onClick={() => alEnsayar({ regla: nueva.trim(), propuesta: null })}>
            {textos.ensayo.ensayar}
          </Boton>
        )}
      </form>
      {error && (
        <div className="memoria-error" role="alert">
          {error}
          {!lista && <Boton onClick={() => (setError(null), void leer())}>{textos.fallo.reintentar}</Boton>}
        </div>
      )}
      {lista?.length === 0 && <p>{t.vacio}</p>}
      {todas.length >= MUCHAS && (
        <label className="buscar">
          <Search size={15} aria-hidden="true" />
          <input type="search" aria-label={t.buscar(todas.length)} placeholder={t.buscar(todas.length)} value={busca} onChange={(e) => setBusca(e.target.value)} />
        </label>
      )}
      {todas.length > 0 && !encontradas.length && <p>{t.sinCoincidencias}</p>}
      <ul>
        {encontradas.map((d) => (
          <li key={d.id}>
            {abierta?.id === d.id && abierta.como === "editar" ? (
              <form onSubmit={guardar}>
                <textarea autoFocus aria-label={t.campo} rows={2} value={abierta.texto} onChange={(e) => setAbierta({ ...abierta, texto: e.target.value })} />
                <Boton type="submit" variante="principal">
                  {t.deAcuerdo}
                </Boton>
                <Boton onClick={() => setAbierta(null)}>{t.cancelar}</Boton>
              </form>
            ) : (
              <>
                <span>{d.texto}</span>
                {(d.propuso || d.guardada) && (
                  <small className={d.propuso ? `ia-${d.propuso}` : undefined}>
                    {d.propuso && <span className="punto" aria-hidden="true" />} {d.propuso ? textos.ias[d.propuso] : t.tu}
                    {d.guardada && `, ${new Date(d.guardada).toLocaleDateString("es-MX", { day: "numeric", month: "short" })}`}
                  </small>
                )}
                <Boton aria-label={`${t.editar}: ${d.texto}`} title={t.editar} data-origen={`editar-${d.id}`} onClick={() => abrir("editar", d)}>
                  <Pencil size={15} aria-hidden="true" />
                </Boton>
                <Boton aria-label={`${t.quitar}: ${d.texto}`} title={t.quitar} data-origen={`quitar-${d.id}`} onClick={() => abrir("quitar", d)}>
                  <Trash2 size={15} aria-hidden="true" />
                </Boton>
                {d.prueba && (
                  <p className="memoria-prueba">
                    {textos.leccion.seVio} {d.prueba.visto}{" "}
                    <button type="button" onClick={() => alVerComparacion(d.prueba!.comparacion)}>
                      {textos.leccion.verla}
                    </button>
                  </p>
                )}
                {abierta?.id === d.id && (
                  <div className="memoria-seguro">
                    {t.seguro}
                    <Boton variante="grana" onClick={() => quitar(d.id)}>
                      {t.si}
                    </Boton>
                    <Boton autoFocus onClick={() => setAbierta(null)}>
                      {t.no}
                    </Boton>
                  </div>
                )}
              </>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}
