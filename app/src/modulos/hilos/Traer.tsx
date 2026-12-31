import { Import } from "lucide-react";
import { useState } from "react";
import type { Asomo, Cual, DeFuera, Fuera } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hace } from "../../ui/hora";
import { NombreIa } from "../../ui/NombreIa";
import "./Traer.css";

const t = textos.traer;
/** Con más, la lista se corta y se busca. */
const DE_UNA_VEZ = 40;

const clave = (c: Cual) => `${c.ia} ${c.id}`;

type Props = { puente: Puente; proyecto: { id: number; nombre: string }; ahora: number };

/** Las conversaciones que la persona tuvo con cada IA fuera de Malacate. Se usa con `key` del proyecto. */
export function Traer({ puente, proyecto, ahora }: Props) {
  const [fuera, setFuera] = useState<Fuera | null>(null);
  const [marcadas, setMarcadas] = useState<string[]>([]);
  const [busca, setBusca] = useState("");
  const [ocupado, setOcupado] = useState<"leer" | "traer" | null>(null);
  const [dicho, setDicho] = useState<{ bien: string | null; mal: string[] } | null>(null);
  const [asomos, setAsomos] = useState<Record<string, Asomo | string>>({});

  async function leer() {
    if (ocupado) return;
    setOcupado("leer");
    setDicho(null);
    try {
      setFuera(await puente.deFuera(proyecto.id));
    } catch (e) {
      setDicho({ bien: null, mal: [explicar(e)] });
    }
    setOcupado(null);
  }

  async function traer() {
    const cuales = (fuera?.conversaciones ?? []).filter((c) => marcadas.includes(clave(c)));
    if (ocupado || !cuales.length) return;
    setOcupado("traer");
    setDicho(null);
    try {
      const { hilos, fallas } = await puente.traer(proyecto.id, cuales.map(({ ia, id }) => ({ ia, id })));
      const titulo = (cual: Cual) => visible(cuales.find((c) => clave(c) === clave(cual))?.titulo ?? cual.id);
      setDicho({ bien: hilos.length ? t.hechas(hilos.length) : null, mal: fallas.map(([cual, e]) => `${titulo(cual)}: ${e.tipo === "NoSeLee" ? visible(e.dato) : explicar(e)}`) });
      setMarcadas([]);
      setFuera(await puente.deFuera(proyecto.id));
    } catch (e) {
      setDicho({ bien: null, mal: [explicar(e)] });
    }
    setOcupado(null);
  }

  async function asomarse(c: DeFuera) {
    const cual = clave(c);
    if (asomos[cual]) return setAsomos(({ [cual]: _, ...resto }) => resto);
    const visto = await puente.asomarse(proyecto.id, { ia: c.ia, id: c.id }).catch((e) => explicar(e));
    setAsomos((a) => ({ ...a, [cual]: visto }));
  }

  const marcar = (cuales: string[], si: boolean) => setMarcadas((m) => (si ? [...new Set([...m, ...cuales])] : m.filter((c) => !cuales.includes(c))));

  if (!fuera)
    return (
      <div className="traer-inicio">
        <Boton onClick={() => void leer()} aria-disabled={!!ocupado}>
          <Import size={16} aria-hidden="true" /> {ocupado ? t.leyendo : t.boton}
        </Boton>
        <small>{t.detalle}</small>
        {dicho?.mal.map((m) => (
          <p key={m} role="alert">
            {m}
          </p>
        ))}
      </div>
    );

  const buscado = busca.trim().toLowerCase();
  const hay = fuera.conversaciones.filter((c) => !buscado || `${c.titulo} ${c.carpeta}`.toLowerCase().includes(buscado));
  const lista = (titulo: string, detalle: string | null, suyas: DeFuera[]) => {
    if (!suyas.length) return null;
    const vistas = suyas.slice(0, DE_UNA_VEZ);
    const libres = vistas.filter((c) => !c.traida).map(clave);
    const todas = libres.length > 0 && libres.every((c) => marcadas.includes(c));
    return (
      <section aria-label={titulo}>
        <h3>{titulo}</h3>
        {detalle && <small>{detalle}</small>}
        {/* Las que no se sabe de quién son se marcan de una en una. */}
        {!detalle && libres.length > 1 && (
          <label className="traer-todas">
            <input type="checkbox" checked={todas} onChange={(e) => marcar(libres, e.target.checked)} /> {t.todas(libres.length)}
          </label>
        )}
        <ul>
          {vistas.map((c) => {
            const cual = clave(c);
            const asomo = asomos[cual];
            const nombre = visible(c.titulo);
            return (
              <li key={cual}>
                <label>
                  <input type="checkbox" disabled={c.traida} checked={marcadas.includes(cual)} onChange={(e) => marcar([cual], e.target.checked)} />
                  <span>
                    <strong>{nombre}</strong>
                    <span className="traer-datos">
                      <NombreIa ia={c.ia} />
                      <small>{c.traida ? t.yaEsta : hace(c.movida, ahora)}</small>
                      {c.de.tipo !== "Este" && <code>{visible(c.carpeta)}</code>}
                      {c.de.tipo === "Varios" && <small>{t.tambien(c.de.dato.map(visible).join(", "))}</small>}
                    </span>
                  </span>
                </label>
                <Boton aria-expanded={!!asomo} aria-label={`${asomo ? t.cerrar : t.ver}: ${nombre}`} onClick={() => void asomarse(c)}>
                  {asomo ? t.cerrar : t.ver}
                </Boton>
                {typeof asomo === "string" && <p role="alert">{asomo}</p>}
                {asomo && typeof asomo !== "string" && (
                  <dl>
                    <dt>{t.primero(asomo.mensajes)}</dt>
                    <dd>{visible(asomo.primero)}</dd>
                    {asomo.ultimo && (
                      <>
                        <dt>{t.ultimo}</dt>
                        <dd>{visible(asomo.ultimo)}</dd>
                      </>
                    )}
                  </dl>
                )}
              </li>
            );
          })}
        </ul>
        {suyas.length > vistas.length && <small>{t.hayMas(suyas.length - vistas.length)}</small>}
      </section>
    );
  };

  return (
    <section className="traer" aria-label={t.titulo}>
      <h2>{t.titulo}</h2>
      <p>{t.explica}</p>
      {fuera.conversaciones.length > 8 && <input type="search" value={busca} placeholder={t.buscar} aria-label={t.buscar} onChange={(e) => setBusca(e.target.value)} />}
      {lista(t.deEste(visible(proyecto.nombre)), null, hay.filter((c) => c.de.tipo === "Este"))}
      {lista(t.sinDuenio, t.sinDuenioDetalle(visible(proyecto.nombre)), hay.filter((c) => c.de.tipo !== "Este"))}
      {!hay.length && <p>{buscado ? t.nadaAsi : t.nada}</p>}
      {fuera.ajenas > 0 && <small>{t.ajenas(fuera.ajenas)}</small>}
      {fuera.sin_leer.map(([ia, motivo]) => (
        <small key={ia}>{motivo ? t.noSeLeyo(textos.ias[ia], visible(motivo)) : t.noDeja(textos.ias[ia])}</small>
      ))}
      {dicho?.bien && <p role="status">{dicho.bien}</p>}
      {dicho?.mal.map((m) => (
        <p key={m} role="alert">
          {m}
        </p>
      ))}
      <div className="campo-acciones">
        <Boton variante="principal" aria-disabled={!!ocupado} disabled={!marcadas.length} onClick={() => void traer()}>
          {ocupado === "traer" ? t.trayendo : t.traer(marcadas.length)}
        </Boton>
        <Boton onClick={() => setFuera(null)}>{t.listo}</Boton>
      </div>
    </section>
  );
}
