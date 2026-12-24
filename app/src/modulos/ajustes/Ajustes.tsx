import { useEffect, useState, type ReactNode } from "react";
import type { Ajustes as Valores } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Pestanas } from "../../ui/Pestanas";
import "./ajustes.css";

const t = textos.ajustes;
const PARTES = (["permisos", "hilos", "apariencia"] as const).map((id) => ({ id, nombre: t.partes[id] }));
const APARIENCIAS = (["Sistema", "Clara", "Oscura"] as const).map((id) => ({ id, nombre: t.apariencias[id] }));

const A_LA_VEZ = [1, 2, 3, 4, 5, 6, 7, 8].map((n) => ({ id: String(n), nombre: String(n) }));

type Props = {
  puente: Puente;
  alVolver: () => void;
  /** Los permisos del proyecto elegido. */
  permisos: ReactNode;
};

export function Ajustes({ puente, alVolver, permisos }: Props) {
  const [parte, setParte] = useState<(typeof PARTES)[number]["id"]>("permisos");
  return (
    <div className="ajustes">
      <div>
        <Boton onClick={alVolver}>{textos.motores.volver}</Boton>
      </div>
      <h1>{t.titulo}</h1>
      <Pestanas etiqueta={t.titulo} opciones={PARTES} valor={parte} alElegir={setParte} />
      {parte === "permisos" ? (permisos ?? <p>{t.sinProyecto}</p>) : <Generales puente={puente} parte={parte} />}
    </div>
  );
}

/** Lo que vale para toda la app. */
function Generales({ puente, parte }: { puente: Puente; parte: "hilos" | "apariencia" }) {
  const [valor, setValor] = useState<Valores | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    puente.ajustes().then(
      (a) => vivo && setValor(a),
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente]);

  async function guardar(cambio: Partial<Valores>) {
    if (!valor) return;
    const antes = valor;
    const nuevo = { ...valor, ...cambio };
    setValor(nuevo);
    setError(null);
    try {
      await puente.cambiarAjustes(nuevo);
    } catch (e) {
      setValor(antes);
      setError(explicar(e));
    }
  }

  return (
    <section>
      <h2>{parte === "hilos" ? t.aLaVez : t.colores}</h2>
      <p>{parte === "hilos" ? t.aLaVezDetalle : t.coloresDetalle}</p>
      {valor && parte === "hilos" && (
        <Pestanas juntas etiqueta={t.aLaVez} opciones={A_LA_VEZ} valor={String(valor.hilos_a_la_vez)} alElegir={(n) => void guardar({ hilos_a_la_vez: Number(n) })} />
      )}
      {valor && parte === "hilos" && (
        <>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.ayudantes} encendido={valor.ayudantes} alCambiar={() => void guardar({ ayudantes: !valor.ayudantes })} />
            <span>{t.ayudantes}</span>
          </div>
          <p>{t.ayudantesDetalle}</p>
        </>
      )}
      {valor && parte === "apariencia" && (
        <Pestanas juntas etiqueta={t.colores} opciones={APARIENCIAS} valor={valor.apariencia} alElegir={(apariencia) => void guardar({ apariencia })} />
      )}
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
