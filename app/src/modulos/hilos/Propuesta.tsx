import { useContext, useRef, useState } from "react";
import type { Ia, Modo, Parte, Tras } from "../../contratos";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { MarcaEstado } from "../../ui/MarcaEstado";
import { Menu } from "../../ui/Menu";
import { Encadenados } from "./Encadenados";
import { Abiertas, Trato } from "./trato";

const t = textos.propuesta;

const igual = (titulo: string) => titulo.split(/\s+/).filter(Boolean).join(" ").toLowerCase();

type Borrador = Parte & { n: number; ia: Ia | null; modo: Modo };

export function Propuesta({ numero, partes }: { numero: number; partes: Parte[] }) {
  const trato = useContext(Trato);
  const abiertas = useContext(Abiertas);
  const [borradores, setBorradores] = useState<Borrador[] | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [hecha, setHecha] = useState(false);
  const [fallas, setFallas] = useState<string[]>([]);
  const [sinGuardar, setSinGuardar] = useState(0);
  // El segundo clic puede llegar antes de que el botón se apague.
  const enMarcha = useRef(false);
  if (!trato) return null;
  const { puente, hilo, modo, ias, modos, eleccion, alAbiertos } = trato;
  // Lo que la IA esconda con caracteres invisibles se ve, y así se envía.
  const lista: Borrador[] =
    borradores ?? partes.map((p, n) => ({ ...p, titulo: visible(p.titulo), objetivo: visible(p.objetivo), n: n + 1, ia: null, modo }));
  const delPlan = trato.delPlan(numero);
  const esperan = trato.esperan.filter((e) => e.propuesta === numero);
  const yaAbierta = hecha || trato.abriendo || delPlan.length > 0 || esperan.length > 0 || abiertas.split(",").includes(String(numero));
  /** A quién espera, con el nombre que lleve ahora. La que se quitó ya no se espera. */
  const tras = (p: Borrador): Tras[] =>
    (p.despues_de ?? []).flatMap((d): Tras[] => {
      if (d.tipo !== "Parte") return [d];
      const n = partes.findIndex((x) => igual(x.titulo) === igual(d.dato)) + 1;
      const suya = lista.find((x) => x.n === n);
      return suya ? [{ tipo: "Parte", dato: suya.titulo.trim() }] : [];
    });
  const elecciones = lista.map((p) => eleccion(p.ia, p.modo));
  const listo = lista.length > 0 && !ocupado && lista.every((p, i) => p.titulo.trim() && p.objetivo.trim() && elecciones[i]);
  const cambiar = (n: number, cambio: Partial<Borrador>) => setBorradores(lista.map((p) => (p.n === n ? { ...p, ...cambio } : p)));

  async function abrir() {
    if (!listo || enMarcha.current) return;
    enMarcha.current = true;
    setOcupado(true);
    setFallas([]);
    try {
      const nuevas = lista.map((p, i) => ({
        repositorio: null,
        agente: null,
        titulo: p.titulo.trim(),
        envio: { ...elecciones[i]!, texto: p.objetivo, tarea: p.tarea, ...(p.nivel && { nivel: p.nivel }) },
        ...(tras(p).length > 0 && { despues_de: tras(p) }),
      }));
      const { abiertos, esperan, fallas } = await puente.abrirPropuesta(hilo, numero, nuevas);
      setFallas(fallas.map(([titulo, error]) => t.falla(visible(titulo), explicar(error))));
      setSinGuardar(Math.max(0, ...abiertos.map((a) => a.sin_guardar)));
      // Si no se abrió ninguna, se puede volver a intentar.
      if (abiertos.length + esperan.length) {
        setHecha(true);
        alAbiertos(abiertos);
      }
    } catch (e) {
      if ((e as { tipo?: string }).tipo === "YaAbierta") setHecha(true);
      setFallas([explicar(e)]);
    }
    enMarcha.current = false;
    setOcupado(false);
  }

  return (
    <section className="propuesta formulario" aria-label={t.titulo}>
      <strong>{yaAbierta ? t.plan : t.titulo}</strong>
      {yaAbierta ? (
        <>
          {delPlan.length + esperan.length > 0 ? (
            <ul className="propuesta-hilos">
              {delPlan.map(({ hilo: h, nombre, marca, texto }) => (
                <li key={h.id}>
                  <strong>{nombre}</strong>
                  <span className={`proyectos-estado ${marca}`}>
                    <MarcaEstado marca={marca} />
                    <span>{h.ia ? `${texto} · ${textos.ias[h.ia]}` : texto}</span>
                  </span>
                  <Boton aria-label={t.ver(nombre)} onClick={() => trato.alVer(h.id)}>
                    {textos.equipo.abrir}
                  </Boton>
                </li>
              ))}
            </ul>
          ) : (
            <ul>
              {partes.map((p, i) => (
                <li key={i}>
                  <strong>{visible(p.titulo)}</strong>
                  <span>{visible(p.objetivo)}</span>
                </li>
              ))}
            </ul>
          )}
          <Encadenados puente={puente} lista={esperan} nombreDe={trato.nombreTras} alAbierto={(a) => alAbiertos([a])} />
          <small>{delPlan.length > 0 ? t.sigue : trato.abriendo ? t.abriendo : t.yaAbierta}</small>
        </>
      ) : (
        <>
          <p>{t.detalle}</p>
          {lista.map((p, i) => (
            <fieldset key={p.n} disabled={ocupado}>
              <legend>{t.parte(p.n)}</legend>
              <small>
                {t.tarea(textos.tareas[p.tarea])}
                {p.nivel && ` · ${textos.balance.trabajo(p.nivel)}`}
              </small>
              {tras(p).length > 0 && <small>{t.tras(tras(p).map((d) => (d.tipo === "Parte" ? `«${d.dato}»` : trato.nombreTras(d))).join(", "))}</small>}
              <label className="campo">
                <span>{t.nombre}</span>
                <input type="text" value={p.titulo} maxLength={80} onChange={(e) => cambiar(p.n, { titulo: e.target.value })} />
              </label>
              <label className="campo">
                <span>{t.objetivo}</span>
                <textarea rows={Math.min(16, Math.max(3, Math.ceil(p.objetivo.length / 60) + p.objetivo.split("\n").length - 1))} value={p.objetivo} onChange={(e) => cambiar(p.n, { objetivo: e.target.value })} />
              </label>
              <div className="propuesta-controles">
                <Menu
                  etiqueta={t.ia(p.n)}
                  valor={p.ia ?? ""}
                  opciones={[
                    { id: "", ...t.automatica },
                    ...ias.map((ia) => ({ id: ia, nombre: textos.ias[ia], ia })),
                  ]}
                  alElegir={(ia) => cambiar(p.n, { ia: (ia || null) as Ia | null })}
                />
                <Menu
                  etiqueta={t.modo(p.n)}
                  valor={elecciones[i]?.modo ?? p.modo}
                  opciones={modos(p.ia).map((id) => ({ id, ...textos.modos[id] }))}
                  alElegir={(x) => cambiar(p.n, { modo: x as Modo })}
                />
                <Boton aria-label={t.quitar(p.n)} onClick={() => setBorradores(lista.filter((x) => x.n !== p.n))}>
                  {t.quitarCorto}
                </Boton>
              </div>
            </fieldset>
          ))}
          {!lista.length && <p>{t.vacia}</p>}
          {elecciones.includes(null) && <p>{textos.proyectos.sinIa}</p>}
          {lista.length > 0 && (
            <Boton variante="principal" disabled={!listo} onClick={() => void abrir()}>
              {ocupado ? t.abriendo : t.abrir(lista.length)}
            </Boton>
          )}
        </>
      )}
      {sinGuardar > 0 && <p>{textos.abrirHilo.sinGuardar(sinGuardar)}</p>}
      {fallas.length > 0 && (
        <div className="propuesta-fallas" role="alert">
          {fallas.map((f) => (
            <p key={f}>{f}</p>
          ))}
        </div>
      )}
    </section>
  );
}
