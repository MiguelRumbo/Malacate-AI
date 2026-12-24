import { useEffect, useState, type ReactNode } from "react";
import type { Apariencia } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Pestanas } from "../../ui/Pestanas";
import "./ajustes.css";

const t = textos.ajustes;
const PARTES = (["permisos", "apariencia"] as const).map((id) => ({ id, nombre: t.partes[id] }));
const APARIENCIAS = (["Sistema", "Clara", "Oscura"] as const).map((id) => ({ id, nombre: t.apariencias[id] }));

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
      {parte === "apariencia" ? <Tema puente={puente} /> : (permisos ?? <p>{t.sinProyecto}</p>)}
    </div>
  );
}

function Tema({ puente }: { puente: Puente }) {
  const [valor, setValor] = useState<Apariencia | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    puente.ajustes().then(
      (a) => vivo && setValor(a.apariencia),
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente]);

  async function guardar(apariencia: Apariencia) {
    const antes = valor;
    setValor(apariencia);
    setError(null);
    try {
      await puente.cambiarAjustes({ apariencia });
    } catch (e) {
      setValor(antes);
      setError(explicar(e));
    }
  }

  return (
    <section>
      <h2>{t.colores}</h2>
      <p>{t.coloresDetalle}</p>
      {valor && <Pestanas juntas etiqueta={t.colores} opciones={APARIENCIAS} valor={valor} alElegir={(a) => void guardar(a)} />}
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
