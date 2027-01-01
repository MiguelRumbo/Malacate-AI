import { ChevronRight, SlidersHorizontal } from "lucide-react";
import type { CSSProperties, KeyboardEvent, ReactNode } from "react";
import type { Ajustes } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { useHora } from "../../ui/Fondo";
import { CON_IMAGEN, horaDe, IMAGENES } from "../../ui/fondos";
import { Interruptor } from "../../ui/Interruptor";
import { Pantalla } from "../../ui/Pantalla";
import { Pestanas } from "../../ui/Pestanas";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import type { DeAjustes } from "./Ajustes";

const t = textos.ajustes;
const FONDOS = [...CON_IMAGEN, "Ninguno"] as const;
/** A cuántos lugares queda, por el lado más corto: el carrusel da la vuelta. */
const vuelta = (n: number) => ((n + FONDOS.length + 2) % FONDOS.length) - 2;
const APARIENCIAS = (["Clara", "Oscura", "Sistema"] as const).map((id) => ({ id, nombre: t.apariencias[id] }));
const VIDRIOS = (["Translucido", "Denso", "Apagado"] as const).map((id) => ({ id, nombre: t.vidrios[id] }));

/** Cuánto trabajo a la vez, en tres medidas. Lo que alguien ya tenía y no es ninguna de ellas se queda como está. */
const CARGAS = { poco: [1, 1], normal: [3, 1], mucho: [6, 2] } as const;
type Carga = keyof typeof CARGAS;
const cargaDe = ({ hilos_a_la_vez, pesados_a_la_vez }: Ajustes) => (Object.keys(CARGAS) as Carga[]).find((c) => CARGAS[c][0] === hilos_a_la_vez && CARGAS[c][1] === pesados_a_la_vez) ?? null;

/** Un ajuste de sí o no. */
function Si({ nombre, detalle, encendido, alCambiar }: { nombre: string; detalle?: string; encendido: boolean; alCambiar: () => void }) {
  return (
    <Renglon nombre={nombre} detalle={detalle}>
      <Interruptor etiqueta={nombre} encendido={encendido} alCambiar={alCambiar} />
    </Renglon>
  );
}

export function General({ marco, valor, guardar, error, alAvanzado }: DeAjustes & { alAvanzado: () => void }) {
  const hora = useHora(valor.hora);
  const { fondo } = valor;
  const tecla = (e: KeyboardEvent<HTMLElement>) => {
    const paso = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
    if (!paso) return;
    e.preventDefault();
    const sigue = (FONDOS.indexOf(fondo) + paso + FONDOS.length) % FONDOS.length;
    guardar({ fondo: FONDOS[sigue]! });
    e.currentTarget.querySelectorAll<HTMLElement>('[role="radio"]')[sigue]?.focus();
  };
  return (
    <Pantalla {...marco} dato={fondo === "Ninguno" ? t.fondos.Ninguno : t.conHora(t.fondos[fondo], t.horas[hora])} detalle={fondo === "Ninguno" ? t.sinImagen : valor.hora ? t.horaFija : t.horaSigue}>
      <Tarjeta vidrio="denso" titulo={t.fondo}>
        {/* «Carousel depth»: el elegido al frente y los demás atrás, a los lados. */}
        <div className="fondos" role="radiogroup" aria-label={t.fondo} onKeyDown={tecla}>
          {FONDOS.map((cual, i) => {
            const lejos = vuelta(i - FONDOS.indexOf(fondo));
            return (
              <button
                key={cual}
                type="button"
                role="radio"
                aria-checked={cual === fondo}
                tabIndex={cual === fondo ? 0 : -1}
                style={{ "--lejos": lejos, "--hondo": Math.abs(lejos) } as CSSProperties}
                onClick={() => guardar({ fondo: cual })}
              >
                {cual === "Ninguno" ? <span className="fondos-liso" /> : <img src={IMAGENES[cual][hora].mini} alt="" width={320} height={200} draggable={false} />}
                <span>{t.fondos[cual]}</span>
              </button>
            );
          })}
        </div>
      </Tarjeta>
      <Tarjeta vidrio="denso">
        <div className="lista">
          <Renglon nombre={t.colores}>
            <Pestanas juntas etiqueta={t.colores} opciones={APARIENCIAS} valor={valor.apariencia} alElegir={(apariencia) => guardar({ apariencia })} />
          </Renglon>
          {fondo !== "Ninguno" && <Si nombre={t.sigueHora} encendido={valor.hora === null} alCambiar={() => guardar({ hora: valor.hora === null ? horaDe(new Date()) : null })} />}
          <Si nombre={t.avisar} encendido={valor.avisar} alCambiar={() => guardar({ avisar: !valor.avisar })} />
          <Si nombre={t.segundoPlano} detalle={t.segundoPlanoDetalle} encendido={valor.segundo_plano} alCambiar={() => guardar({ segundo_plano: !valor.segundo_plano })} />
        </div>
        {error && <p role="alert">{error}</p>}
      </Tarjeta>
      <button type="button" className="vidrio medio ajustes-avanzado" onClick={alAvanzado}>
        <SlidersHorizontal size={16} aria-hidden="true" />
        <span className="renglon-texto">
          <span>{t.avanzado}</span>
          <small className="apoyo">{t.avanzadoDetalle}</small>
        </span>
        <ChevronRight size={16} aria-hidden="true" />
      </button>
    </Pantalla>
  );
}

/** Lo que casi nadie cambia. */
export function Avanzado({ marco, valor, guardar, error, tope, alVolver }: DeAjustes & { tope: ReactNode; alVolver: () => void }) {
  const carga = cargaDe(valor);
  return (
    <Pantalla {...marco} dato={t.avanzado} detalle={t.deFabrica} acciones={<Boton onClick={alVolver}>{t.volver}</Boton>}>
      <Tarjeta vidrio="denso">
        <div className="lista">
          <Renglon nombre={t.carga} detalle={carga ? t.cargaDetalle[carga] : t.cargaPropia(valor.hilos_a_la_vez, valor.pesados_a_la_vez)}>
            <Pestanas
              juntas
              etiqueta={t.carga}
              opciones={(Object.keys(CARGAS) as Carga[]).map((id) => ({ id, nombre: t.cargas[id] }))}
              valor={carga}
              alElegir={(id) => guardar({ hilos_a_la_vez: CARGAS[id][0], pesados_a_la_vez: CARGAS[id][1] })}
            />
          </Renglon>
          <Renglon nombre={t.vidrio} detalle={t.vidrioDetalle}>
            <Pestanas juntas etiqueta={t.vidrio} opciones={VIDRIOS} valor={valor.vidrio} alElegir={(vidrio) => guardar({ vidrio })} />
          </Renglon>
          <Si nombre={t.vidrioSolo} encendido={valor.vidrio_solo} alCambiar={() => guardar({ vidrio_solo: !valor.vidrio_solo })} />
          <Si nombre={t.contar} detalle={t.contarDetalle} encendido={valor.contar_cada_hilo} alCambiar={() => guardar({ contar_cada_hilo: !valor.contar_cada_hilo })} />
          {tope}
        </div>
        {error && <p role="alert">{error}</p>}
      </Tarjeta>
    </Pantalla>
  );
}
