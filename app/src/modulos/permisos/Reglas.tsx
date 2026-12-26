import { Lock, Trash2, TriangleAlert } from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import type { ClaseRegla, Modo, Proyecto, Regla } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Pestanas } from "../../ui/Pestanas";
import { hora } from "../../ui/hora";
import "./permisos.css";

const t = textos.reglas;
const MODOS = (["Plan", "Preguntar", "Auto"] as const).map((id) => ({ id, nombre: textos.modos[id].nombre }));

/** `abierto`: el proyecto no tiene aislamiento. */
type Props = { puente: Puente; proyecto: Proyecto; abierto?: boolean; alGuardado: (proyecto: Proyecto) => void };

/** Qué pueden hacer las IAs en un proyecto. Se usa con `key` del proyecto. */
export function Reglas({ puente, proyecto, abierto = false, alGuardado }: Props) {
  const [reglas, setReglas] = useState<Regla[] | null>(null);
  const [nuevo, setNuevo] = useState("");
  const [avisando, setAvisando] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const { modo } = proyecto.reglas;

  const decir = useCallback((e: unknown) => {
    const errores: Record<string, string> = t.errores;
    setError(errores[(e as { tipo?: string }).tipo ?? ""] ?? explicar(e));
  }, []);
  const leer = useCallback(() => puente.reglasDePermiso(proyecto.id).then(setReglas, decir), [puente, proyecto.id, decir]);
  useEffect(() => void leer(), [leer]);

  async function pedir(accion: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await accion();
    } catch (e) {
      decir(e);
    }
    setOcupado(false);
  }

  const cambiarModo = (nuevoModo: Modo) =>
    void pedir(async () => {
      alGuardado(await puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, modo: nuevoModo }));
      setAvisando(false);
    });
  const agregar = (e: FormEvent) => {
    e.preventDefault();
    void pedir(async () => {
      const regla = await puente.agregarFreno(proyecto.id, nuevo);
      setReglas((r) => [...(r ?? []), regla]);
      setNuevo("");
    });
  };
  const quitar = (id: number) =>
    void pedir(async () => {
      await puente.quitarRegla(id);
      setReglas((r) => r && r.filter((x) => x.id !== id));
    });

  const lista = (clase: ClaseRegla, vacio: string) => {
    const suyas = reglas?.filter((r) => r.clase === clase);
    if (!suyas) return null;
    if (!suyas.length) return <p>{vacio}</p>;
    return (
      <ul>
        {suyas.map((r) => (
          <li key={r.id}>
            <div>
              <code>{visible(r.texto)}</code>
              <small>{t.agregada(hora(r.creada / 1000))}</small>
            </div>
            <Boton aria-label={`${t.quitar}: ${visible(r.texto)}`} title={t.quitar} onClick={() => quitar(r.id)}>
              <Trash2 size={15} aria-hidden="true" />
            </Boton>
          </li>
        ))}
      </ul>
    );
  };

  const libre = modo === "SinFreno";
  return (
    <div className="reglas">
      <p>{t.detalle(proyecto.nombre)}</p>
      {error && <p role="alert">{error}</p>}
      <section className="reglas-modo">
        <div>
          <h2>{t.empieza}</h2>
          <p>{textos.modos[modo].detalle}.</p>
        </div>
        <Pestanas juntas etiqueta={t.empieza} opciones={MODOS} valor={modo as (typeof MODOS)[number]["id"]} alElegir={cambiarModo} />
      </section>

      <section>
        <h2>{t.siempre}</h2>
        <p>
          <Lock size={14} aria-hidden="true" /> {t.fija}
        </p>
        <ul className="reglas-fijas">
          {t.lista.map((algo) => (
            <li key={algo}>{algo}</li>
          ))}
        </ul>
      </section>

      <section>
        <h2>{t.frenos}</h2>
        <p>{t.frenosDetalle}</p>
        {lista("Freno", t.sinFrenos)}
        <form onSubmit={agregar}>
          <input aria-label={t.nuevo} placeholder={t.marcador} value={nuevo} onChange={(e) => setNuevo(e.target.value)} />
          <Boton type="submit" aria-disabled={ocupado}>
            {t.agregar}
          </Boton>
        </form>
      </section>

      <section>
        <h2>{t.permitidos}</h2>
        <p>{t.permitidosDetalle}</p>
        {lista("Permiso", t.sinPermitidos)}
      </section>

      <section>
        <h2>{t.herramientas}</h2>
        <p>{t.herramientasDetalle}</p>
        {lista("Herramienta", t.sinHerramientas)}
      </section>

      <section>
        <h2>{t.sitios}</h2>
        <p>{t.sitiosDetalle}</p>
        {lista("Sitio", t.sinSitios)}
      </section>

      <section className={`reglas-libre ${libre || avisando ? "encendido" : ""}`}>
        <TriangleAlert size={17} aria-hidden="true" />
        <div>
          <h2>{libre ? t.libreEncendido : t.libreApagado}</h2>
          <p>{t.libreDetalle(proyecto.nombre)}</p>
          {abierto && (libre || avisando) && <p role="status">{t.libreAbierto}</p>}
          {avisando && (
            <div className="reglas-seguro" role="alertdialog" aria-label={t.libreSeguro}>
              <strong>{t.libreSeguro}</strong>
              <p>{t.libreAviso}</p>
              <Boton variante="grana" aria-disabled={ocupado} onClick={() => cambiarModo("SinFreno")}>
                {t.libreSi}
              </Boton>
              <Boton autoFocus onClick={() => setAvisando(false)}>
                {t.libreNo}
              </Boton>
            </div>
          )}
        </div>
        <Interruptor etiqueta={textos.modos.SinFreno.nombre} encendido={libre} alCambiar={() => (libre ? cambiarModo("Auto") : setAvisando(!avisando))} />
      </section>
    </div>
  );
}
