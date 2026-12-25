import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { EnMapa, Mapa as Datos } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import type { Marca } from "../../ui/estados";
import "./mapa.css";

const t = textos.mapa;
const A_LA_VISTA = 12;
const MARGEN = { izquierda: 140, derecha: 28 };
const CARRIL = 72;
const CURVA = 28;

export type Trabajado = EnMapa & { nombre: string; marca: Marca; texto: string };

/** Qué pasaría al unirlo, en palabras. */
export function queUne({ union, copia }: EnMapa): string {
  if (!union) return t.union.sinSaber;
  if (union.unida) return t.union.unida;
  if (!union.adelante && copia.tipo === "Sana") return t.union.nada;
  if (!union.choca) return t.union.sinSaber;
  return union.choca.length ? t.union.choca(union.choca.slice(0, 3).map(visible), union.choca.length) : t.union.libre;
}

const HORA = 3_600_000;
const PASOS = [1, 2, 6, 12, 24, 48, 96, 168, 336, 720, 2160].map((h) => h * HORA);

/** Hasta seis marcas, en horas o días cerrados de este equipo. */
function marcas(desde: number, hasta: number): { ms: number; texto: string }[] {
  const paso = PASOS.find((p) => (hasta - desde) / p <= 6) ?? hasta - desde;
  const medianoche = new Date(desde).setHours(0, 0, 0, 0);
  const lista = [];
  for (let ms = medianoche + Math.ceil((desde - medianoche) / paso) * paso; ms < hasta; ms += paso) {
    const cuando = new Date(ms);
    const enDias = paso >= 24 * HORA || cuando.getHours() === 0;
    lista.push({ ms, texto: enDias ? cuando.toLocaleDateString("es-MX", { day: "numeric", month: "short" }) : cuando.toLocaleTimeString("es-MX", { hour: "2-digit", minute: "2-digit", hourCycle: "h23" }) });
  }
  return lista;
}

/** Los trabajos frente a lo publicado. La lista de abajo dice lo mismo con palabras. */
export function Mapa({ datos, trabajos, ahora, alElegir }: { datos: Datos; trabajos: Trabajado[]; ahora: number; alElegir: (carpeta: string) => void }) {
  const marco = useRef<HTMLDivElement>(null);
  const [ancho, setAncho] = useState(760);
  useLayoutEffect(() => {
    const m = marco.current;
    if (!m) return;
    if (m.clientWidth) setAncho(m.clientWidth);
    if (typeof ResizeObserver === "undefined") return;
    const observador = new ResizeObserver(() => m.clientWidth && setAncho(m.clientWidth));
    observador.observe(m);
    return () => observador.disconnect();
  }, []);
  // Una hora fija: que el reloj avance no mueve el dibujo a cada rato.
  const [hoy, setHoy] = useState(ahora);
  useEffect(() => setHoy(Date.now()), [datos]);

  const { publicado } = datos;
  if (!publicado || !trabajos.length) return null;
  const vistos = [...trabajos].sort((a, b) => b.hasta - a.hasta).slice(0, A_LA_VISTA).sort((a, b) => a.desde - b.desde);
  const inicio = Math.min(...vistos.map((v) => v.desde), hoy - HORA);
  const util = ancho - MARGEN.izquierda - MARGEN.derecha;
  const x = (ms: number) => MARGEN.izquierda + ((Math.min(ms, hoy) - inicio) / (hoy - inicio)) * util;
  // Uno recién abierto también necesita lugar para su curva.
  const nace = (v: EnMapa) => Math.min(x(v.desde), x(hoy) - CURVA * 2 - 8);
  // Uno arriba, uno abajo; el más nuevo, más cerca de la línea.
  const arriba = Math.ceil(vistos.length / 2);
  const abajo = vistos.length - arriba;
  const medio = 40 + arriba * CARRIL;
  const alto = medio + abajo * CARRIL + 24;

  return (
    <div className="mapa">
      <div className="mapa-dibujo" ref={marco} style={{ height: alto }}>
        <svg width={ancho} height={alto} aria-hidden="true">
          {/* La última no se encima con «Hoy». */}
          {marcas(inicio, hoy)
            .filter((m) => x(hoy) - x(m.ms) > 52)
            .map((m) => (
              <text key={m.ms} x={x(m.ms)} y={14} textAnchor="middle">
                {m.texto}
              </text>
            ))}
          <text x={x(hoy)} y={14} textAnchor="middle" className="hoy">
            {t.hoy}
          </text>
          <line x1={x(hoy)} x2={x(hoy)} y1={22} y2={alto} className="mapa-hoy" />
          {vistos.map((v, i) => {
            const sube = i % 2 === 0;
            const lejos = Math.ceil((sube ? arriba : abajo) - Math.floor(i / 2));
            const y = medio + (sube ? -1 : 1) * (lejos * CARRIL - 22);
            const signo = sube ? 1 : -1;
            const regresa = !!v.union?.unida;
            const x0 = nace(v);
            const x1 = Math.max(x(v.hasta), x0 + CURVA + (regresa ? CURVA : 8));
            const fin = regresa ? x1 - CURVA : x1;
            const cambios = v.tramos.slice(1).map((c) => ({ ...c, x: Math.min(fin, Math.max(x0 + CURVA, x(c.desde))) }));
            return (
              <g key={v.carpeta} className={v.tramos[0] ? `ia-${v.tramos[0].ia}` : undefined}>
                <path d={`M${x0} ${medio} V${y + signo * CURVA} Q${x0} ${y} ${x0 + CURVA} ${y} H${cambios[0]?.x ?? fin}`} />
                {cambios.map((c, n) => (
                  <path key={c.desde} className={`ia-${c.ia}`} d={`M${c.x} ${y} H${cambios[n + 1]?.x ?? fin}`} />
                ))}
                {regresa && <path className={v.tramos.length ? `ia-${v.tramos.at(-1)!.ia}` : undefined} d={`M${fin} ${y} Q${x1} ${y} ${x1} ${y + signo * CURVA} V${medio}`} />}
                {cambios.map((c) => (
                  <circle key={c.desde} cx={c.x} cy={y} r={5} className="mapa-nudo" />
                ))}
                {!regresa &&
                  (v.marca === "teNecesita" || v.marca === "detenido" ? (
                    <rect x={x1} y={y - 10} width={5} height={20} className={v.marca} />
                  ) : v.marca === "trabajando" ? (
                    <circle cx={x1} cy={y} r={7} className={`mapa-punta ${v.tramos.length ? `ia-${v.tramos.at(-1)!.ia}` : ""}`} />
                  ) : null)}
                <circle cx={x0} cy={medio} r={4} className="mapa-nace" />
              </g>
            );
          })}
          <line x1={0} x2={MARGEN.izquierda - 24} y1={medio} y2={medio} className="mapa-antes" />
          <line x1={MARGEN.izquierda - 24} x2={x(hoy)} y1={medio} y2={medio} className="mapa-publicado" />
        </svg>
        <div className="mapa-main" style={{ top: medio - 44 }}>
          <strong>{t.publicado}</strong>
          <code>{visible(publicado.rama)}</code>
        </div>
        {vistos.map((v, i) => {
          const sube = i % 2 === 0;
          const lejos = Math.ceil((sube ? arriba : abajo) - Math.floor(i / 2));
          const y = medio + (sube ? -1 : 1) * (lejos * CARRIL - 22);
          // Sin lugar a la derecha, va del otro lado de su curva.
          const cabe = nace(v) + 14 + 180 < ancho;
          const donde = cabe ? { left: nace(v) + 14, maxWidth: ancho - nace(v) - 14 } : { right: ancho - nace(v) + 8, maxWidth: nace(v) - MARGEN.izquierda };
          return (
            <button key={v.carpeta} type="button" className={`mapa-nombre ${v.marca}`} style={{ ...donde, top: y - 44 }} onClick={() => alElegir(v.carpeta)}>
              <span>{v.nombre}</span>
              <small>{v.texto}</small>
            </button>
          );
        })}
      </div>
      <p className="mapa-leyenda" aria-hidden="true">
        <span className="uno">{t.leyenda.trabajando}</span>
        <span className="dos">{t.leyenda.cambio}</span>
        <span className="tres">{t.leyenda.necesita}</span>
        <span>{t.leyenda.regreso}</span>
      </p>
      <p>{publicado.remoto ? t.remoto : t.local}</p>
      {trabajos.length > vistos.length && <p>{t.recientes(vistos.length, trabajos.length)}</p>}
    </div>
  );
}
