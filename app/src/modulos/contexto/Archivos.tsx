import { Pin, Trash2, X } from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import type { Adjunto, Candidato, Ia } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Mas } from "../../ui/Mas";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { usePedir } from "./pedir";

const t = textos.archivos;
const cifra = (n: number) => n.toLocaleString("es-MX");
const cambiar = (apagadas: Ia[], ia: Ia) => (apagadas.includes(ia) ? apagadas.filter((x) => x !== ia) : [...apagadas, ia]);

type PorAgregar = Candidato & { cual: number; tapar: boolean };
const listo = (c: PorAgregar) => !c.problema && (c.secretos.length === 0 || c.tapar);

const decirlo = (e: unknown) => {
  const { tipo, dato } = (e ?? {}) as { tipo?: string; dato?: unknown };
  return tipo === "NoSePuede" ? visible(String(dato)) : ((t.errores as Record<string, string>)[tipo ?? ""] ?? explicar(e));
};

/** Los archivos, carpetas y enlaces del proyecto. */
export function useArchivos(puente: Puente, proyecto: number) {
  const [lista, setLista] = useState<Adjunto[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const leer = useCallback(() => {
    setError(null);
    return puente.adjuntos(proyecto).then(setLista, (e) => setError(decirlo(e)));
  }, [puente, proyecto]);
  useEffect(() => void leer(), [leer]);
  const poner = (a: Adjunto) => setLista((l) => (l?.some((x) => x.id === a.id) ? l.map((x) => (x.id === a.id ? a : x)) : [...(l ?? []), a]));
  return { lista, error, leer, poner, sacar: (id: number) => setLista((l) => l && l.filter((a) => a.id !== id)) };
}

type Adjuntos = ReturnType<typeof useArchivos>;

export const queEs = (a: Adjunto) => (a.falta ? t.falta : a.fijado ? t.fijado : t.clase[a.origen.tipo]);

/** Quiénes lo reciben, una por una. */
const Reciben = ({ ias, apagadas, nombre, alCambiar }: { ias: Ia[]; apagadas: Ia[]; nombre: string; alCambiar: (ia: Ia) => void }) => (
  <div role="group" aria-label={t.reciben}>
    <p className="apoyo">{t.reciben}</p>
    {ias.map((ia) => (
      <div key={ia} className={`renglon contexto-ia ia-${ia}`}>
        <span className="renglon-texto">
          <span>
            <span className="punto" aria-hidden="true" /> {textos.ias[ia]}
          </span>
        </span>
        <Interruptor etiqueta={t.recibe(textos.ias[ia], nombre)} encendido={!apagadas.includes(ia)} alCambiar={() => alCambiar(ia)} />
      </div>
    ))}
  </div>
);

type PropsNuevos = { puente: Puente; proyecto: number; ias: Ia[]; que: "Archivo" | "Carpeta" | "Enlace"; adjuntos: Adjuntos; alCerrar: (nuevo: Adjunto | null) => void };

/** Elegir, revisar qué llevan y quién los recibe. Se usa con `key` de cada vez que se abre. */
export function NuevosArchivos({ puente, proyecto, ias, que, adjuntos, alCerrar }: PropsNuevos) {
  const [porAgregar, setPorAgregar] = useState<PorAgregar[] | null>(null);
  const [enlace, setEnlace] = useState("");
  const [apagadas, setApagadas] = useState<Ia[]>([]);
  const { ocupado, error, decir, pedir } = usePedir(decirlo);

  useEffect(() => {
    if (que === "Enlace") return;
    let vivo = true;
    puente.elegirParaAdjuntar(que === "Carpeta").then(
      (elegidos) => {
        if (!vivo) return;
        if (elegidos.length) setPorAgregar(elegidos.map((c, cual) => ({ ...c, cual, tapar: false })));
        else alCerrar(null);
      },
      (e) => vivo && decir(e),
    );
    return () => void (vivo = false);
    // Una vez por cada vez que se abre: preguntar otra vez abriría otra ventana del sistema.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const agregar = () =>
    void pedir(async () => {
      let nuevo: Adjunto | null = null;
      // Los que ya entraron salen de la lista: si uno falla, el resto se puede intentar otra vez.
      for (const c of (porAgregar ?? []).filter(listo)) {
        nuevo = await puente.adjuntar(proyecto, c.cual, c.tapar, apagadas);
        adjuntos.poner(nuevo);
        setPorAgregar((p) => p && p.filter((x) => x.cual !== c.cual));
      }
      alCerrar(nuevo);
    });
  const enlazar = (e: FormEvent) => {
    e.preventDefault();
    void pedir(async () => {
      const nuevo = await puente.adjuntarEnlace(proyecto, enlace, apagadas);
      adjuntos.poner(nuevo);
      alCerrar(nuevo);
    });
  };
  const buenos = porAgregar?.filter(listo).length ?? 0;
  const quienes = <Reciben ias={ias} apagadas={apagadas} nombre={t.porAgregar} alCambiar={(ia) => setApagadas(cambiar(apagadas, ia))} />;
  if (que === "Enlace")
    return (
      <Tarjeta vidrio="denso" titulo={t.enlazar} nota={t.detalle}>
        <form className="formulario" onSubmit={enlazar}>
          <input autoFocus className="entrada" type="text" aria-label={t.campoEnlace} placeholder={t.marcador} value={enlace} onChange={(e) => setEnlace(e.target.value)} />
          {quienes}
          {error && <p role="alert">{error}</p>}
          <div className="campo-acciones">
            <Boton type="submit" variante="principal" aria-disabled={ocupado}>
              {t.guardarEnlace}
            </Boton>
            <Boton onClick={() => alCerrar(null)}>{t.cancelar}</Boton>
          </div>
        </form>
      </Tarjeta>
    );
  return (
    <Tarjeta
      vidrio="denso"
      className="recorre"
      titulo={t.porAgregar}
      nota={t.detalle}
      aria-label={t.porAgregar}
      pie={
        <>
          {porAgregar && (
            <Boton variante="principal" disabled={!buenos} aria-disabled={ocupado} onClick={agregar}>
              {ocupado ? t.agregando : t.agregarN(buenos)}
            </Boton>
          )}
          <Boton onClick={() => alCerrar(null)}>{t.cancelar}</Boton>
        </>
      }
    >
      <ul className="lista">
        {porAgregar?.map((c) => {
          const nombre = visible(c.nombre);
          return (
            <li key={c.cual} className={`contexto-nuevo ${listo(c) ? "" : "contexto-secreto"}`}>
              <div className="renglon">
                <span className="renglon-texto">
                  <span>{c.secretos.length ? t.secreto(nombre) : nombre}</span>
                  <small>{c.problema ?? (c.secretos.length ? `${t.lineas(c.secretos)} ${c.tapar ? t.tapado : t.fuera}` : c.carpeta ? t.Carpeta : c.tokens === null ? t.sinTokens : t.tokens(cifra(c.tokens)))}</small>
                </span>
                <Boton className="boton-icono" aria-label={`${t.dejar}: ${nombre}`} title={t.dejar} onClick={() => setPorAgregar((p) => p && p.filter((x) => x.cual !== c.cual))}>
                  <X size={16} aria-hidden="true" />
                </Boton>
              </div>
              {!c.problema && c.secretos.length > 0 && !c.tapar && <Boton onClick={() => setPorAgregar((p) => p && p.map((x) => (x.cual === c.cual ? { ...x, tapar: true } : x)))}>{t.tapar}</Boton>}
            </li>
          );
        })}
      </ul>
      {porAgregar && quienes}
      {error && <p role="alert">{error}</p>}
    </Tarjeta>
  );
}

/** Se usa con `key` del archivo. */
export function DetalleArchivo({ puente, adjunto: a, ias, adjuntos }: { puente: Puente; adjunto: Adjunto; ias: Ia[]; adjuntos: Adjuntos }) {
  const [quitando, setQuitando] = useState(false);
  const { ocupado, error, pedir } = usePedir(decirlo);
  const nombre = visible(a.nombre);
  const releer = () => void adjuntos.leer();
  const guardar = (fijado: boolean, sin: Ia[]) => void pedir(async () => adjuntos.poner(await puente.cambiarAdjunto(a.id, fijado, sin)), releer);
  return (
    <Tarjeta
      vidrio="denso"
      className="recorre"
      titulo={nombre}
      nota={`${a.falta ? t.falta : t[a.origen.tipo]}${a.tokens !== null ? `, ${t.tokens(cifra(a.tokens))}` : ""}`}
      aparte={<Mas grupos={[[{ id: "quitar", nombre: t.quitar, icono: Trash2, alElegir: () => setQuitando(true) }]]} />}
    >
      {quitando && (
        <div className="casilla pregunta-seguro">
          <p>{t.seguro}</p>
          <div>
            <Boton variante="grana" disabled={ocupado} onClick={() => void pedir(async () => (await puente.quitarAdjunto(a.id), adjuntos.sacar(a.id)), releer)}>
              {t.si}
            </Boton>
            <Boton autoFocus onClick={() => setQuitando(false)}>
              {t.no}
            </Boton>
          </div>
        </div>
      )}
      {a.origen.tipo === "Carpeta" && <code className="comando">{visible(a.origen.dato.ruta)}</code>}
      <div title={t.nota}>
        <Reciben ias={ias} apagadas={a.apagadas} nombre={nombre} alCambiar={(ia) => guardar(a.fijado, cambiar(a.apagadas, ia))} />
      </div>
      {a.tokens !== null && (
        <>
          <hr className="linea" />
          <Renglon icono={<Pin size={16} aria-hidden="true" />} nombre={t.fijar} detalle={t.ayudaFijar(cifra(a.tokens))}>
            <Interruptor etiqueta={`${t.fijar}: ${nombre}`} encendido={a.fijado} disabled={ocupado} alCambiar={() => guardar(!a.fijado, a.apagadas)} />
          </Renglon>
        </>
      )}
      {error && <p role="alert">{error}</p>}
    </Tarjeta>
  );
}
