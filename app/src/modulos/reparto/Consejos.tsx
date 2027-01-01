import { Trash2 } from "lucide-react";
import { useState } from "react";
import type { Proyecto, Reglas, ReglaDeReparto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Mas } from "../../ui/Mas";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";

const t = textos.consejos;

/** Las reglas que no nombran ningún trabajo: no eligen quién lo hace, se las lee cada IA. */
export const consejosDe = ({ reglas }: Proyecto) => reglas.reparto.filter((r) => !r.tareas.length);

type Props = { puente: Puente; proyecto: Proyecto; alGuardado: (proyecto: Proyecto) => void };

function useGuardar({ puente, proyecto, alGuardado }: Props) {
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);
  async function hacer(que: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    await que().catch((e) => setError(explicar(e)));
    setOcupado(false);
  }
  const guardar = (cambio: Partial<Reglas>) => hacer(async () => alGuardado(await puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, ...cambio })));
  return { ocupado, error, hacer, guardar };
}

/** Se usa con `key` del consejo. */
export function DetalleConsejo({ consejo, ...p }: Props & { consejo: ReglaDeReparto }) {
  const [texto, setTexto] = useState(consejo.texto);
  const { ocupado, error, guardar } = useGuardar(p);
  const cambiar = (cambio: Partial<ReglaDeReparto>) => guardar({ reparto: p.proyecto.reglas.reparto.map((r) => (r.id === consejo.id ? { ...r, ...cambio } : r)) });
  const igual = !texto.trim() || texto.trim() === consejo.texto;
  return (
    <Tarjeta
      vidrio="denso"
      titulo={t.titulo}
      nota={t.detalle}
      aparte={<Mas grupos={[[{ id: "quitar", nombre: t.quitar, icono: Trash2, apagada: ocupado, alElegir: () => void guardar({ reparto: p.proyecto.reglas.reparto.filter((r) => r.id !== consejo.id) }) }]]} />}
    >
      <textarea className="entrada" aria-label={t.titulo} rows={4} maxLength={500} value={texto} onChange={(e) => setTexto(e.target.value)} />
      <Renglon nombre={t.encendido}>
        <Interruptor etiqueta={consejo.texto} encendido={consejo.encendida} disabled={ocupado} alCambiar={() => void cambiar({ encendida: !consejo.encendida })} />
      </Renglon>
      {error && <p role="alert">{error}</p>}
      <div className="tarjeta-pie">
        <Boton disabled={ocupado || igual} onClick={() => void cambiar({ texto: texto.trim() })}>
          {t.guardar}
        </Boton>
      </div>
    </Tarjeta>
  );
}

/** Lo que la persona le dice a cada IA del proyecto y, aparte, lo que les explica Malacate. */
export function ParaCadaIa(p: Props) {
  const [suyo, setSuyo] = useState(p.proyecto.reglas.manual);
  const [manual, setManual] = useState<string | null>(null);
  const { ocupado, error, hacer, guardar } = useGuardar(p);
  return (
    <Tarjeta vidrio="denso" className="recorre" titulo={t.paraCada} nota={t.paraCadaDetalle}>
      <textarea className="entrada" aria-label={t.paraCada} rows={4} maxLength={4000} value={suyo} placeholder={t.ejemplo} onChange={(e) => setSuyo(e.target.value)} />
      {error && <p role="alert">{error}</p>}
      <div className="tarjeta-pie">
        <Boton disabled={ocupado || suyo.trim() === p.proyecto.reglas.manual} onClick={() => void guardar({ manual: suyo.trim() })}>
          {t.guardar}
        </Boton>
        <button type="button" className="enlace" aria-expanded={manual !== null} onClick={() => (manual === null ? void hacer(async () => setManual(await p.puente.manual(p.proyecto.id))) : setManual(null))}>
          {manual === null ? t.ver : t.ocultar}
        </button>
      </div>
      {manual !== null && <pre className="comando">{manual}</pre>}
    </Tarjeta>
  );
}
