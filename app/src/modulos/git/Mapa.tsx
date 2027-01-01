import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { EnMapa, Mapa as Datos } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { MarcaEstado } from "../../ui/MarcaEstado";
import type { Marca } from "../../ui/estados";
import "./mapa.css";

const t = textos.mapa;
const A_LA_VISTA = 12;
const MARGEN = { izquierda: 120, derecha: 40 };
const CARRIL = 56;
const CURVA = 56;
const RENGLON = 24;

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

/** Los hilos frente a lo publicado. Pulsar uno lo abre. */
export function Mapa({ datos, trabajos, ahora, alElegir }: { datos: Datos; trabajos: Trabajado[]; ahora: number; alElegir: (cual: Trabajado) => void }) {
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
  const nace = (v: EnMapa) => Math.min(x(v.desde), x(hoy) - CURVA * 2);
  // Uno arriba, uno abajo; el más nuevo, más cerca de la línea.
  const arriba = Math.ceil(vistos.length / 2);
  const abajo = vistos.length - arriba;
  const medio = 24 + RENGLON + arriba * CARRIL;
  const alto = medio + abajo * CARRIL + RENGLON + 8;
  const carril = (i: number) => {
    const sube = i % 2 === 0;
    const lejos = (sube ? arriba : abajo) - Math.floor(i / 2);
    return { sube, y: medio + (sube ? -1 : 1) * lejos * CARRIL };
  };

  return (
    <div className="mapa">
      <div className="mapa-dibujo" ref={marco} style={{ height: alto }}>
        <svg width={ancho} height={alto} aria-hidden="true">
          {/* La última no se encima con «Ahora». */}
          {marcas(inicio, hoy)
            .filter((m) => x(hoy) - x(m.ms) > 64)
            .map((m) => (
              <text key={m.ms} x={x(m.ms)} y={14} textAnchor="middle">
                {m.texto}
              </text>
            ))}
          <text x={x(hoy)} y={14} textAnchor="middle" className="hoy">
            {t.hoy}
          </text>
          <line x1={x(hoy)} x2={x(hoy)} y1={24} y2={alto} className="mapa-hoy" />
          {vistos.map((v, i) => {
            const { y } = carril(i);
            const regresa = !!v.union?.unida;
            const x0 = nace(v);
            const x1 = Math.max(x(v.hasta), x0 + CURVA + (regresa ? CURVA : 8));
            const fin = regresa ? x1 - CURVA : x1;
            const cambios = v.tramos.slice(1).map((c) => ({ ...c, x: Math.min(fin, Math.max(x0 + CURVA, x(c.desde))) }));
            // El color es de quien trabaja ahora, y va en su último tramo.
            const obra = v.marca === "trabajando" ? "obra" : "";
            const ultima = v.tramos.length ? `ia-${v.tramos.at(-1)!.ia} ${obra}` : "";
            return (
              <g key={v.carpeta} className={cambios.length ? undefined : ultima}>
                <path d={`M${x0} ${medio} C${x0 + CURVA / 2} ${medio} ${x0 + CURVA / 3} ${y} ${x0 + CURVA} ${y} H${cambios[0]?.x ?? fin}`} />
                {cambios.map((c, n) => (
                  <path key={c.desde} className={n === cambios.length - 1 ? ultima : undefined} d={`M${c.x} ${y} H${cambios[n + 1]?.x ?? fin}`} />
                ))}
                {regresa && <path className={ultima} d={`M${fin} ${y} C${fin + (CURVA * 2) / 3} ${y} ${fin + CURVA / 2} ${medio} ${x1} ${medio}`} />}
                {cambios.map((c) => (
                  <circle key={c.desde} cx={c.x} cy={y} r={5} className="mapa-nudo" />
                ))}
                {v.marca === "sinVer" && !regresa && <circle cx={x1} cy={y} r={6} className="mapa-nace" />}
                <circle cx={x0} cy={medio} r={5} className="mapa-nace" />
              </g>
            );
          })}
          <line x1={0} x2={x(hoy)} y1={medio} y2={medio} className="mapa-publicado" />
        </svg>
        <div className="mapa-main" style={{ top: medio - 44 }} title={publicado.remoto ? t.remoto : t.local}>
          <strong>{t.publicado}</strong>
          <small>{visible(publicado.rama)}</small>
        </div>
        {vistos.map((v, i) => {
          const { sube, y } = carril(i);
          // Sin lugar a la derecha, va del otro lado de su curva.
          const cabe = nace(v) + CURVA + 240 < ancho;
          const donde = cabe ? { left: nace(v) + CURVA - 8, maxWidth: ancho - nace(v) - CURVA } : { right: ancho - x(hoy) + 8, maxWidth: x(hoy) - MARGEN.izquierda };
          return (
            <button key={v.carpeta} type="button" className={`mapa-nombre ${v.marca}`} style={{ ...donde, top: sube ? y - RENGLON - 4 : y + 4 }} title={queUne(v)} onClick={() => alElegir(v)}>
              <strong>{v.nombre}</strong>
              {v.marca !== "quieto" && <MarcaEstado marca={v.marca} />}
              <small>{v.texto}</small>
            </button>
          );
        })}
      </div>
      {trabajos.length > vistos.length && <p className="apoyo">{t.recientes(vistos.length, trabajos.length)}</p>}
    </div>
  );
}
