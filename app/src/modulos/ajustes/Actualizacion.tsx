import { useEffect, useRef, useState } from "react";
import type { VersionNueva } from "../../contratos";
import type { Puente } from "../../puente";
import { explicarActualizar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Respuesta } from "../../ui/Respuesta";
import "./ajustes.css";

const t = textos.actualizaciones;

type Props = { puente: Puente; version: VersionNueva; alCerrar: () => void; alInstalar: () => void };

/** Las novedades de la versión nueva y el botón que la instala. */
export function Actualizacion({ puente, version, alCerrar, alInstalar }: Props) {
  const [bajando, setBajando] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const principal = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const antes = document.activeElement as HTMLElement | null;
    return () => antes?.focus();
  }, []);

  // Al bajar, el botón se apaga y pierde el foco.
  useEffect(() => {
    if (!bajando) principal.current?.focus();
  }, [bajando]);

  async function actualizar() {
    setBajando(true);
    setError(null);
    try {
      if (await puente.actualizar()) alInstalar();
    } catch (e) {
      setError(explicarActualizar(e));
    }
    setBajando(false);
  }

  return (
    <section
      className="actualizacion"
      role="dialog"
      aria-label={t.titulo(version.version)}
      onKeyDown={(e) => {
        if (e.key === "Escape" && !bajando) alCerrar();
      }}
    >
      <strong>{t.titulo(version.version)}</strong>
      {/* Las notas son dato: se dibujan como lo que escribe una IA, sin HTML. */}
      <div className="actualizacion-notas" tabIndex={0}>
        <Respuesta texto={version.notas} />
      </div>
      {bajando && <p role="status">{t.bajando}</p>}
      {error && <p role="alert">{error}</p>}
      <div className="actualizacion-botones">
        <Boton ref={principal} variante="principal" disabled={bajando} onClick={() => void actualizar()}>
          {t.actualizar}
        </Boton>
        <Boton disabled={bajando} onClick={alCerrar}>
          {t.ahoraNo}
        </Boton>
      </div>
    </section>
  );
}
