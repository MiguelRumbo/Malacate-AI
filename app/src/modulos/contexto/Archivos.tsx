import { File, Folder, Link, Pin, X } from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import type { Adjunto, Candidato, Ia, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import "./archivos.css";

const t = textos.archivos;
const IAS = Object.keys(textos.ias) as Ia[];
const ICONOS = { Archivo: File, Carpeta: Folder, Enlace: Link };
const cifra = (n: number) => n.toLocaleString("es-MX");
const cambiar = (apagadas: Ia[], ia: Ia) => (apagadas.includes(ia) ? apagadas.filter((x) => x !== ia) : [...apagadas, ia]);

type PorAgregar = Candidato & { cual: number; tapar: boolean };
const listo = (c: PorAgregar) => !c.problema && (c.secretos.length === 0 || c.tapar);

/** Se usa con `key` del proyecto. */
export function Archivos({ puente, proyecto }: { puente: Puente; proyecto: Proyecto }) {
  const [lista, setLista] = useState<Adjunto[] | null>(null);
  const [porAgregar, setPorAgregar] = useState<PorAgregar[]>([]);
  const [enlace, setEnlace] = useState<string | null>(null);
  const [apagadas, setApagadas] = useState<Ia[]>([]);
  const [quitando, setQuitando] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);

  const decir = useCallback((e: unknown) => {
    const { tipo, dato } = (e ?? {}) as { tipo?: string; dato?: unknown };
    const errores: Record<string, string> = t.errores;
    setError(tipo === "NoSePuede" ? visible(String(dato)) : (errores[tipo ?? ""] ?? explicar(e)));
  }, []);
  const leer = useCallback(() => puente.adjuntos(proyecto.id).then(setLista, decir), [puente, proyecto.id, decir]);
  useEffect(() => void leer(), [leer]);

  async function pedir(accion: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await accion();
    } catch (e) {
      await leer();
      decir(e);
    }
    setOcupado(false);
  }

  const cancelar = () => {
    setPorAgregar([]);
    setEnlace(null);
    setApagadas([]);
  };
  const elegir = (carpeta: boolean) =>
    void pedir(async () => {
      const elegidos = await puente.elegirParaAdjuntar(carpeta);
      if (!elegidos.length) return;
      cancelar();
      setPorAgregar(elegidos.map((c, cual) => ({ ...c, cual, tapar: false })));
    });
  const agregar = () =>
    void pedir(async () => {
      // Los que ya entraron salen de la lista: si uno falla, el resto se puede intentar otra vez.
      for (const c of porAgregar.filter(listo)) {
        const nuevo = await puente.adjuntar(proyecto.id, c.cual, c.tapar, apagadas);
        setLista((l) => [...(l ?? []), nuevo]);
        setPorAgregar((p) => p.filter((x) => x.cual !== c.cual));
      }
      cancelar();
    });
  const enlazar = (e: FormEvent) => {
    e.preventDefault();
    void pedir(async () => {
      const nuevo = await puente.adjuntarEnlace(proyecto.id, enlace ?? "", apagadas);
      setLista((l) => [...(l ?? []), nuevo]);
      cancelar();
    });
  };
  const guardar = (a: Adjunto, fijado: boolean, sin: Ia[]) =>
    void pedir(async () => {
      const cambiado = await puente.cambiarAdjunto(a.id, fijado, sin);
      setLista((l) => l && l.map((x) => (x.id === a.id ? cambiado : x)));
    });
  const quitar = (id: number) =>
    void pedir(async () => {
      setQuitando(null);
      await puente.quitarAdjunto(id);
      setLista((l) => l && l.filter((a) => a.id !== id));
    });

  const buenos = porAgregar.filter(listo).length;
  const fijados = lista?.filter((a) => a.fijado) ?? [];
  const quienes = (
    <div className="archivos-reciben" role="group" aria-label={t.reciben}>
      <strong>{t.reciben}</strong>
      {IAS.map((ia) => (
        <span key={ia} className={`ia-${ia}`}>
          <span className="punto" aria-hidden="true" />
          {textos.ias[ia]}
          <Interruptor etiqueta={textos.ias[ia]} encendido={!apagadas.includes(ia)} alCambiar={() => setApagadas(cambiar(apagadas, ia))} />
        </span>
      ))}
    </div>
  );

  return (
    <div className="archivos">
      <h1>{t.titulo}</h1>
      <p>{t.detalle(proyecto.nombre)}</p>
      <div className="archivos-acciones">
        <Boton variante="principal" aria-disabled={ocupado} onClick={() => elegir(false)}>
          {t.agregar}
        </Boton>
        <Boton aria-disabled={ocupado} onClick={() => elegir(true)}>
          {t.vincular}
        </Boton>
        <Boton onClick={() => (cancelar(), setEnlace(""))}>{t.enlazar}</Boton>
      </div>
      {error && (
        <div className="archivos-error" role="alert">
          {error} {!lista && <Boton onClick={() => (setError(null), void leer())}>{textos.fallo.reintentar}</Boton>}
        </div>
      )}

      {enlace !== null && (
        <form className="archivos-nuevos" onSubmit={enlazar}>
          <input autoFocus aria-label={t.campoEnlace} placeholder={t.marcador} value={enlace} onChange={(e) => setEnlace(e.target.value)} />
          {quienes}
          <div className="archivos-acciones">
            <Boton type="submit" variante="principal" aria-disabled={ocupado}>
              {t.guardarEnlace}
            </Boton>
            <Boton onClick={cancelar}>{t.cancelar}</Boton>
          </div>
        </form>
      )}

      {porAgregar.length > 0 && (
        <section className="archivos-nuevos" aria-label={t.porAgregar}>
          <strong>{t.porAgregar}</strong>
          <ul>
            {porAgregar.map((c) => {
              const nombre = visible(c.nombre);
              const fuera = () => setPorAgregar((p) => p.filter((x) => x.cual !== c.cual));
              return (
                <li key={c.cual} className={listo(c) ? undefined : "archivos-grana"}>
                  <div>
                    <strong>{c.secretos.length ? t.secreto(nombre) : nombre}</strong>
                    <small>
                      {c.problema ??
                        (c.secretos.length ? `${t.lineas(c.secretos)} ${c.tapar ? t.tapado : t.fuera}` : c.carpeta ? t.Carpeta : c.tokens === null ? t.sinTokens : t.tokens(cifra(c.tokens)))}
                    </small>
                  </div>
                  {!c.problema && c.secretos.length > 0 && !c.tapar && (
                    <Boton onClick={() => setPorAgregar((p) => p.map((x) => (x.cual === c.cual ? { ...x, tapar: true } : x)))}>{t.tapar}</Boton>
                  )}
                  <Boton aria-label={`${t.dejar}: ${nombre}`} title={t.dejar} onClick={fuera}>
                    <X size={15} aria-hidden="true" />
                  </Boton>
                </li>
              );
            })}
          </ul>
          {quienes}
          <div className="archivos-acciones">
            <Boton variante="principal" disabled={!buenos} aria-disabled={ocupado} onClick={agregar}>
              {ocupado ? t.agregando : t.agregarN(buenos)}
            </Boton>
            <Boton onClick={cancelar}>{t.cancelar}</Boton>
          </div>
        </section>
      )}

      {!lista && !error && <p>{t.cargando}</p>}
      {lista?.length === 0 && <p>{t.vacio}</p>}
      {fijados.length > 0 && (
        <p>
          <Pin size={14} aria-hidden="true" /> {t.fijados(String(fijados.length), cifra(fijados.reduce((n, a) => n + (a.tokens ?? 0), 0)))}
        </p>
      )}
      <ul>
        {lista?.map((a) => {
          const Icono = ICONOS[a.origen.tipo];
          const nombre = visible(a.nombre);
          return (
            <li key={a.id}>
              <Icono size={16} aria-hidden="true" />
              <div>
                <strong>{nombre}</strong>
                <small className={a.falta ? "archivos-falta" : undefined}>
                  {a.falta ? t.falta : t[a.origen.tipo]}
                  {a.tokens !== null && ` · ${t.tokens(cifra(a.tokens))}`}
                  {a.fijado && ` · ${t.fijado}`}
                </small>
                {a.origen.tipo === "Carpeta" && <code>{visible(a.origen.dato.ruta)}</code>}
              </div>
              <div className="archivos-ias">
                {IAS.map((ia) => (
                  <span key={ia} className={`ia-${ia}`}>
                    <span className="punto" aria-hidden="true" />
                    <small aria-hidden="true">{textos.ias[ia]}</small>
                    <Interruptor etiqueta={t.recibe(textos.ias[ia], nombre)} encendido={!a.apagadas.includes(ia)} alCambiar={() => guardar(a, a.fijado, cambiar(a.apagadas, ia))} />
                  </span>
                ))}
              </div>
              {a.tokens !== null && (
                <Boton aria-label={`${a.fijado ? t.soltar : t.fijar}: ${nombre}`} title={t.ayudaFijar(cifra(a.tokens))} onClick={() => guardar(a, !a.fijado, a.apagadas)}>
                  {a.fijado ? t.soltar : t.fijar}
                </Boton>
              )}
              <Boton aria-label={`${t.quitar}: ${nombre}`} title={t.quitar} onClick={() => setQuitando(a.id)}>
                <X size={15} aria-hidden="true" />
              </Boton>
              {quitando === a.id && (
                <div className="archivos-seguro">
                  {t.seguro}
                  <Boton variante="grana" onClick={() => quitar(a.id)}>
                    {t.si}
                  </Boton>
                  <Boton autoFocus onClick={() => setQuitando(null)}>
                    {t.no}
                  </Boton>
                </div>
              )}
            </li>
          );
        })}
      </ul>
      {!!lista?.length && <p className="archivos-nota">{t.nota}</p>}
    </div>
  );
}
