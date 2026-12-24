import type { Ia } from "../contratos";
import { textos } from "../textos/es";
import "./RielMiniatura.css";

const DESDE = 9;
const RAYAS = 60;

/** Una raya por turno, para saltar en una conversación larga. Con muchos, cada raya junta varios. */
export function RielMiniatura({ turnos, aLaVista, alIr }: { turnos: { turno: number; ia: Ia | null }[]; aLaVista: number | null; alIr: (turno: number) => void }) {
  if (turnos.length < DESDE) return null;
  const junta = Math.ceil(turnos.length / RAYAS);
  const rayas = turnos.filter((_, i) => i % junta === 0);
  const actual = rayas.filter((r) => aLaVista !== null && r.turno <= aLaVista).at(-1)?.turno;
  return (
    <nav className="miniatura" aria-label={textos.miniatura.titulo}>
      {rayas.map(({ turno, ia }, i) => (
        <button key={turno} type="button" className={ia ? `ia-${ia}` : undefined} aria-label={textos.miniatura.ir(i * junta + 1)} title={textos.miniatura.ir(i * junta + 1)} aria-current={turno === actual ? "true" : undefined} onClick={() => alIr(turno)} />
      ))}
    </nav>
  );
}
