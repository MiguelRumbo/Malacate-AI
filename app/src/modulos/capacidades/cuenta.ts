import type { Ia, SinCuenta } from "../../contratos";
import type { Puente } from "../../puente";

type Dicho = [Ia, SinCuenta][];
const VALE = 30 * 60_000;
/** Lo último que se preguntó. Vale para todos los proyectos. */
const hechas = new WeakMap<Puente, { cuando: number; dicho: Promise<Dicho> }>();

/** Les pregunta a las cuentas, sin gastar mensajes. Al volver a la pantalla no se repite hasta media hora después. */
export function preguntarCuentas(puente: Puente, otraVez = false): Promise<Dicho> {
  const antes = hechas.get(puente);
  if (antes && !otraVez && Date.now() - antes.cuando < VALE) return antes.dicho;
  const dicho = puente.buscarDeCuenta();
  hechas.set(puente, { cuando: Date.now(), dicho });
  // Si faltaba la sesión o no contestó, al volver a entrar puede que ya no.
  const olvidar = () => hechas.get(puente)?.dicho === dicho && hechas.delete(puente);
  dicho.then((faltan) => faltan.some(([, que]) => que !== "SinInstalar") && olvidar(), olvidar);
  return dicho;
}
