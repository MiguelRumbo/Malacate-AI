import { Trash2 } from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import type { Decision, Ensayo } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Mas } from "../../ui/Mas";
import { Tarjeta } from "../../ui/Tarjeta";
import { usePedir } from "./pedir";

const t = textos.memoria;

const decirlo = (e: unknown) => (t.errores as Record<string, string>)[(e as { tipo?: string })?.tipo ?? ""] ?? explicar(e);

/** Las decisiones del proyecto. */
export function useDecisiones(puente: Puente, proyecto: number) {
  const [lista, setLista] = useState<Decision[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const leer = useCallback(() => {
    setError(null);
    return puente.decisiones(proyecto).then(setLista, (e) => setError(decirlo(e)));
  }, [puente, proyecto]);
  useEffect(() => void leer(), [leer]);
  /** La pone en su lugar, o al final si es nueva. */
  const poner = (d: Decision) => setLista((l) => (l?.some((x) => x.id === d.id) ? l.map((x) => (x.id === d.id ? d : x)) : [...(l ?? []), d]));
  return { lista, error, leer, poner, sacar: (id: number) => setLista((l) => l && l.filter((d) => d.id !== id)) };
}

type Decisiones = ReturnType<typeof useDecisiones>;

/** De quién es y cuándo se guardó. */
export function deQuien({ propuso, guardada }: Decision) {
  const quien = propuso ? t.de(textos.ias[propuso]) : t.tuya;
  return guardada ? `${quien}, ${new Date(guardada).toLocaleDateString("es-MX", { day: "numeric", month: "short" })}` : quien;
}

type PropsNueva = {
  puente: Puente;
  proyecto: number;
  decisiones: Decisiones;
  /** `null`: comparar está apagado. */
  alEnsayar: ((ensayo: Ensayo) => void) | null;
  alCerrar: (guardada: Decision | null) => void;
};

export function NuevaDecision({ puente, proyecto, decisiones, alEnsayar, alCerrar }: PropsNueva) {
  const [texto, setTexto] = useState("");
  const { ocupado, error, pedir } = usePedir(decirlo);
  const agregar = (e: FormEvent) => {
    e.preventDefault();
    void pedir(async () => {
      const guardada = await puente.guardarDecision(proyecto, texto);
      decisiones.poner(guardada);
      alCerrar(guardada);
    });
  };
  return (
    <Tarjeta vidrio="denso" titulo={t.nueva} nota={t.detalle}>
      <form className="formulario" onSubmit={agregar}>
        <textarea autoFocus className="entrada" aria-label={t.nueva} placeholder={t.marcador} rows={3} value={texto} onChange={(e) => setTexto(e.target.value)} />
        {error && <p role="alert">{error}</p>}
        <div className="campo-acciones">
          <Boton type="submit" variante="principal" disabled={ocupado}>
            {t.agregar}
          </Boton>
          {alEnsayar && (
            <Boton disabled={!texto.trim()} title={textos.ensayo.detalle} onClick={() => alEnsayar({ regla: texto.trim(), propuesta: null })}>
              {textos.ensayo.ensayar}
            </Boton>
          )}
          <Boton onClick={() => alCerrar(null)}>{t.cancelar}</Boton>
        </div>
      </form>
    </Tarjeta>
  );
}

type PropsDetalle = { puente: Puente; decision: Decision; decisiones: Decisiones; alVerComparacion: (id: number) => void };

/** Se usa con `key` de la decisión. */
export function DetalleDecision({ puente, decision, decisiones, alVerComparacion }: PropsDetalle) {
  const [edita, setEdita] = useState<string | null>(null);
  const [quitando, setQuitando] = useState(false);
  const { ocupado, error, pedir } = usePedir(decirlo);
  const siYaNoEsta = (e: unknown) => void ((e as { tipo?: string })?.tipo === "NoExiste" && decisiones.leer());
  return (
    <Tarjeta vidrio="denso" titulo={t.campo} nota={deQuien(decision)} aparte={<Mas grupos={[[{ id: "quitar", nombre: t.quitar, icono: Trash2, alElegir: () => setQuitando(true) }]]} />}>
      {quitando && (
        <div className="casilla pregunta-seguro">
          <p>{t.seguro}</p>
          <div>
            <Boton variante="grana" disabled={ocupado} onClick={() => void pedir(async () => (await puente.quitarDecision(decision.id), decisiones.sacar(decision.id)), siYaNoEsta)}>
              {t.si}
            </Boton>
            <Boton autoFocus onClick={() => setQuitando(false)}>
              {t.no}
            </Boton>
          </div>
        </div>
      )}
      {edita === null ? (
        <>
          <p className="contexto-texto">{decision.texto}</p>
          <p className="apoyo">{t.reciben}</p>
          {decision.prueba && (
            <p className="apoyo">
              {textos.leccion.seVio} {decision.prueba.visto}{" "}
              <button type="button" className="enlace" onClick={() => alVerComparacion(decision.prueba!.comparacion)}>
                {textos.leccion.verla}
              </button>
            </p>
          )}
          <div className="tarjeta-pie">
            <Boton onClick={() => setEdita(decision.texto)}>{t.editar}</Boton>
          </div>
        </>
      ) : (
        <form
          className="formulario"
          onSubmit={(e) => {
            e.preventDefault();
            void pedir(async () => {
              decisiones.poner(await puente.cambiarDecision(decision.id, edita));
              setEdita(null);
            }, siYaNoEsta);
          }}
        >
          <textarea autoFocus className="entrada" aria-label={t.campo} rows={4} value={edita} onChange={(e) => setEdita(e.target.value)} />
          <div className="campo-acciones">
            <Boton type="submit" variante="principal" disabled={ocupado}>
              {t.deAcuerdo}
            </Boton>
            <Boton onClick={() => setEdita(null)}>{t.cancelar}</Boton>
          </div>
        </form>
      )}
      {error && <p role="alert">{error}</p>}
    </Tarjeta>
  );
}
