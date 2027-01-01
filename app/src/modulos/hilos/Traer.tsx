import { ChevronRight, Import, Search } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import type { Asomo, Cual, DeFuera, Fuera } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hace } from "../../ui/hora";
import { NombreIa } from "../../ui/NombreIa";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Tarjeta } from "../../ui/Tarjeta";
import "./Traer.css";

const t = textos.traer;
/** Con más, la lista se corta y se busca. */
const DE_UNA_VEZ = 40;

const clave = (c: Cual) => `${c.ia} ${c.id}`;

type Props = { puente: Puente; marco: Marco; proyecto: { id: number; nombre: string }; ahora: number; alVolver: () => void };

/** Las conversaciones que la persona tuvo con cada IA fuera de Malacate. Se usa con `key` del proyecto. */
export function Traer({ puente, marco, proyecto, ahora, alVolver }: Props) {
  const [fuera, setFuera] = useState<Fuera | null>(null);
  const [marcadas, setMarcadas] = useState<string[]>([]);
  const [busca, setBusca] = useState("");
  const [ocupado, setOcupado] = useState<"leer" | "traer" | null>(null);
  const [dicho, setDicho] = useState<{ bien: string | null; mal: string[] } | null>(null);
  const [viendo, setViendo] = useState<{ cual: string; asomo: Asomo | string | null } | null>(null);

  const leer = useCallback(async () => {
    setOcupado("leer");
    setDicho(null);
    try {
      setFuera(await puente.deFuera(proyecto.id));
    } catch (e) {
      setDicho({ bien: null, mal: [explicar(e)] });
    }
    setOcupado(null);
  }, [puente, proyecto.id]);
  useEffect(() => void leer(), [leer]);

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
    setViendo({ cual, asomo: null });
    const asomo = await puente.asomarse(proyecto.id, { ia: c.ia, id: c.id }).catch((e) => explicar(e));
    setViendo((v) => (v?.cual === cual ? { cual, asomo } : v));
  }

  const marcar = (cuales: string[], si: boolean) => setMarcadas((m) => (si ? [...new Set([...m, ...cuales])] : m.filter((c) => !cuales.includes(c))));
  const plano = (x: string) => x.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  const buscado = plano(busca.trim());
  const hay = (fuera?.conversaciones ?? []).filter((c) => !buscado || plano(`${c.titulo} ${c.carpeta}`).includes(buscado));
  const suyas = hay.filter((c) => c.de.tipo === "Este");
  const otras = hay.filter((c) => c.de.tipo !== "Este");
  const vista = fuera?.conversaciones.find((c) => clave(c) === viendo?.cual);

  const lista = (titulo: string, cuales: DeFuera[]) => (
    <>
      <ul className="lista" aria-label={titulo}>
        {cuales.slice(0, DE_UNA_VEZ).map((c) => {
          const cual = clave(c);
          const nombre = visible(c.titulo);
          return (
            <li key={cual} className={`renglon traer-una ia-${c.ia}`}>
              <input type="checkbox" aria-label={nombre} disabled={c.traida} checked={marcadas.includes(cual)} onChange={(e) => marcar([cual], e.target.checked)} />
              <button type="button" aria-label={`${t.ver}: ${nombre}`} aria-current={viendo?.cual === cual || undefined} onClick={() => void asomarse(c)}>
                <span className="hebra" aria-hidden="true" />
                <span className="renglon-texto">
                  <span>{nombre}</span>
                  <small>{[textos.ias[c.ia], c.traida ? t.yaEsta : hace(c.movida, ahora), c.de.tipo !== "Este" && visible(c.carpeta), c.de.tipo === "Varios" && t.tambien(c.de.dato.map(visible).join(", "))].filter(Boolean).join(", ")}</small>
                </span>
                <ChevronRight size={16} aria-hidden="true" />
              </button>
            </li>
          );
        })}
      </ul>
      {cuales.length > DE_UNA_VEZ && <p className="apoyo">{t.hayMas(cuales.length - DE_UNA_VEZ)}</p>}
    </>
  );
  const libres = suyas.slice(0, DE_UNA_VEZ).filter((c) => !c.traida).map(clave);

  return (
    <Pantalla
      fija
      sobre={marco.sobre}
      dato={marcadas.length ? t.traer(marcadas.length) : t.titulo}
      detalle={t.explica}
      acciones={
        <>
          <Boton onClick={alVolver}>{dicho?.bien ? t.listo : t.cancelar}</Boton>
          <Boton variante="principal" aria-disabled={!!ocupado} disabled={!marcadas.length} onClick={() => void traer()}>
            <Import size={16} aria-hidden="true" /> {ocupado === "traer" ? t.trayendo : t.traer(marcadas.length)}
          </Boton>
        </>
      }
    >
      {dicho?.bien && (
        <div className="vidrio denso aviso-suelto" role="status">
          <p>{dicho.bien}</p>
        </div>
      )}
      {!!dicho?.mal.length && (
        <div className="vidrio denso aviso-suelto" role="alert">
          <div>
            {dicho.mal.map((m) => (
              <p key={m}>{m}</p>
            ))}
          </div>
          {!fuera && <Boton onClick={() => void leer()}>{textos.fallo.reintentar}</Boton>}
        </div>
      )}
      <div className="lado-a-lado traer">
        <Tarjeta vidrio="denso" className="traer-lista">
          <label className="traer-busca">
            <Search size={16} aria-hidden="true" />
            <input type="search" className="entrada" value={busca} placeholder={t.buscar} aria-label={t.buscar} onChange={(e) => setBusca(e.target.value)} />
          </label>
          <div className="recorre">
            {!fuera && !dicho && <p role="status">{t.leyendo}</p>}
            {fuera && !hay.length && <p>{buscado ? t.nadaAsi : t.nada}</p>}
            {libres.length > 1 && (
              <label className="renglon traer-una">
                <input type="checkbox" checked={libres.every((c) => marcadas.includes(c))} onChange={(e) => marcar(libres, e.target.checked)} /> {t.todas(libres.length)}
              </label>
            )}
            {lista(t.deEste(visible(proyecto.nombre)), suyas)}
            {otras.length > 0 && (
              <section aria-label={t.sinDuenio}>
                <h3>{t.sinDuenio}</h3>
                {/* Las que no se sabe de quién son se marcan de una en una. */}
                <p className="apoyo">{t.sinDuenioDetalle(visible(proyecto.nombre))}</p>
                {lista(t.sinDuenio, otras)}
              </section>
            )}
            {!!fuera?.ajenas && <p className="apoyo">{t.ajenas(fuera.ajenas)}</p>}
          </div>
          {!!fuera?.sin_leer.length && (
            <footer className="tarjeta-pie">
              <p className="apoyo">{fuera.sin_leer.map(([ia, motivo]) => (motivo ? t.noSeLeyo(textos.ias[ia], visible(motivo)) : t.noDeja(textos.ias[ia]))).join(" ")}</p>
            </footer>
          )}
        </Tarjeta>
        {vista && viendo ? (
          <Tarjeta
            className="recorre"
            titulo={visible(vista.titulo)}
            nota={
              <>
                <NombreIa ia={vista.ia} /> {t.fuera}
              </>
            }
          >
            {viendo.asomo === null ? (
              <p role="status">{t.leyendo}</p>
            ) : typeof viendo.asomo === "string" ? (
              <p role="alert">{viendo.asomo}</p>
            ) : (
              <>
                <p className="apoyo">{t.primero(viendo.asomo.mensajes)}</p>
                <p className="casilla traer-dicho">{visible(viendo.asomo.primero)}</p>
                {viendo.asomo.ultimo && (
                  <>
                    <p className="apoyo">{t.ultimo}</p>
                    <p className="traer-dicho">{visible(viendo.asomo.ultimo)}</p>
                  </>
                )}
              </>
            )}
          </Tarjeta>
        ) : (
          <Tarjeta>
            <p className="apoyo">{t.elige}</p>
          </Tarjeta>
        )}
      </div>
    </Pantalla>
  );
}
