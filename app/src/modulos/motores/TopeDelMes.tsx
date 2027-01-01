import { useState, type FormEvent } from "react";
import type { Ia } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Renglon } from "../../ui/Tarjeta";
import { leerTope, SIN_LIMITE, type Gastos } from "./gasto";

const t = textos.motores.gasto;

/** El tope que la persona le pone a cada IA sin límite propio. Solo avisa. */
export function TopeDelMes({ gastos, alPoner }: { gastos: Gastos; alPoner: (ia: Ia, tope: number | null) => void }) {
  return SIN_LIMITE.map((ia) => <Tope key={ia} ia={ia} tope={gastos[ia]?.tope ?? null} alPoner={(tope) => alPoner(ia, tope)} />);
}

function Tope({ ia, tope, alPoner }: { ia: Ia; tope: number | null; alPoner: (tope: number | null) => void }) {
  const [texto, setTexto] = useState(tope === null ? "" : String(tope / 1e6));
  const nuevo = leerTope(texto);

  function guardar(e: FormEvent) {
    e.preventDefault();
    if (nuevo !== undefined) alPoner(nuevo);
  }

  return (
    <Renglon nombre={t.tope(textos.ias[ia])} detalle={nuevo === undefined ? <span role="alert">{t.mal}</span> : t.topeDetalle}>
      <form className="motores-tope" onSubmit={guardar}>
        <input className="entrada" type="text" inputMode="decimal" aria-label={`${t.tope(textos.ias[ia])}, ${t.millones}`} value={texto} maxLength={8} placeholder={t.sinTope} aria-invalid={nuevo === undefined} onChange={(e) => setTexto(e.target.value)} />
        <span>{t.millones}</span>
        {nuevo !== undefined && nuevo !== tope && <Boton type="submit">{t.guardar}</Boton>}
      </form>
    </Renglon>
  );
}
