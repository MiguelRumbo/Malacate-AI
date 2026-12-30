import { useState, type FormEvent } from "react";
import type { Ia } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { cifra, dinero, informo, tokens } from "../../ui/formato";
import { delTope, leerTope, type Gasto } from "./gasto";
import { Medidor } from "./Medidor";

const t = textos.motores.gasto;

/** Lo que lleva en el mes una IA sin límite propio, y el tope que le pone la persona. */
export function Tope({ ia, gasto, ahora, alPoner }: { ia: Ia; gasto: Gasto; ahora: number; alPoner: (tope: number | null) => void }) {
  const [texto, setTexto] = useState(gasto.tope === null ? "" : String(gasto.tope / 1e6));
  const [mal, setMal] = useState(false);
  const { suma } = gasto;
  const ventana = delTope(gasto);
  const sabe = suma && (suma.turnos === 0 || informo(suma));

  function guardar(e: FormEvent) {
    e.preventDefault();
    const tope = leerTope(texto);
    setMal(tope === undefined);
    if (tope !== undefined) alPoner(tope);
  }

  return (
    <div className="motor-gasto">
      <h3>{t.titulo}</h3>
      <p>{!sabe ? textos.motores.noDisponible : suma.turnos === 0 ? t.nada : t.lleva(cifra(tokens(suma)), suma.turnos)}</p>
      {sabe && suma.sin_tokens > 0 && <p className="medidor-nota">{t.faltan(suma.sin_tokens)}</p>}
      {sabe && suma.equivalente !== 0 && <p className="medidor-nota">{t.equivale(dinero(suma))}</p>}
      {ventana && <Medidor ia={ia} ventana={ventana} ahora={ahora} nombre={t.tuTope} detalle={ventana.usado >= 100 ? t.pasado : t.de(cifra(gasto.tope!))} />}
      <form onSubmit={guardar}>
        <label>
          {t.poner}
          <input type="text" inputMode="decimal" value={texto} maxLength={8} placeholder={t.sinTope} aria-invalid={mal} onChange={(e) => setTexto(e.target.value)} />
          {t.millones}
        </label>
        <Boton type="submit">{t.guardar}</Boton>
      </form>
      {mal && <p role="alert">{t.mal}</p>}
      <p className="medidor-nota">{t.aviso}</p>
    </div>
  );
}
