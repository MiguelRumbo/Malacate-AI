import { useEffect, useState, type ReactNode } from "react";
import type { Ajustes as Valores, EstadoExtension, Extension, VersionNueva } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { barrer } from "../../ui/movimiento";
import { Pestanas } from "../../ui/Pestanas";
import { Datos } from "./Datos";
import { Avanzado, General } from "./General";
import { Herramientas } from "./Herramientas";
import "./ajustes.css";

const t = textos.ajustes;
const PARTES = (["general", "herramientas", "contrasenas", "datos"] as const).map((id) => ({ id, nombre: t.partes[id] }));
export type ParteDeAjustes = (typeof PARTES)[number]["id"] | "avanzado";

/** Lo que recibe cada parte. `guardar` cambia solo lo que se le da. */
export type DeAjustes = { puente: Puente; marco: Marco; valor: Valores; guardar: (cambio: Partial<Valores>) => void; error: string | null };

type Props = {
  puente: Puente;
  parte: ParteDeAjustes;
  alElegir: (parte: ParteDeAjustes) => void;
  /** Ya se guardó un cambio que se ve en toda la app. */
  alCambiar: (ajustes: Valores) => void;
  extensiones: EstadoExtension[];
  alCambiarExtensiones: (lista: EstadoExtension[]) => void;
  alAbrirExtension: (cual: Extension) => void;
  /** Es de otro módulo: se dibuja dentro de la misma pantalla. */
  contrasenas: (marco: Marco) => ReactNode;
  /** El tope del mes de las IAs sin límite propio. */
  tope: ReactNode;
  /** La que ya se encontró. */
  version: VersionNueva | null;
  alEncontrar: (version: VersionNueva | null) => void;
  alVerVersion: () => void;
};

/** Los de toda la app. Los de un proyecto están en la pantalla del proyecto. */
export function Ajustes({ puente, parte, alElegir, alCambiar, extensiones, alCambiarExtensiones, alAbrirExtension, contrasenas, tope, version, alEncontrar, alVerVersion }: Props) {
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
    const aplicar = async () => {
      await puente.cambiarAjustes(nuevo);
      alCambiar(nuevo);
    };
    try {
      await (cambio.apariencia === "Clara" || cambio.apariencia === "Oscura" ? barrer(cambio.apariencia, aplicar) : aplicar());
    } catch (e) {
      setValor(antes);
      setError(explicar(e));
    }
  }

  const marco: Marco = {
    sobre: t.corto,
    pestanas: <Pestanas etiqueta={t.etiqueta} opciones={PARTES} valor={parte === "avanzado" ? "general" : parte} alElegir={alElegir} />,
  };
  if (parte === "contrasenas") return contrasenas(marco);
  if (!valor)
    return (
      <Pantalla {...marco} dato={t.corto}>
        {error && (
          <p className="vidrio denso ajustes-fallo" role="alert">
            {error}
          </p>
        )}
      </Pantalla>
    );
  const suyo: DeAjustes = { puente, marco, valor, guardar: (cambio) => void guardar(cambio), error };
  if (parte === "herramientas") return <Herramientas {...suyo} extensiones={extensiones} alCambiarExtensiones={alCambiarExtensiones} alAbrir={alAbrirExtension} />;
  if (parte === "datos") return <Datos {...suyo} version={version} alEncontrar={alEncontrar} alVerVersion={alVerVersion} />;
  if (parte === "avanzado") return <Avanzado {...suyo} tope={tope} alVolver={() => alElegir("general")} />;
  return <General {...suyo} alAvanzado={() => alElegir("avanzado")} />;
}
