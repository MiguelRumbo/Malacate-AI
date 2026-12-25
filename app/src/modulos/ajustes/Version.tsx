import { useEffect, useState } from "react";
import type { VersionNueva } from "../../contratos";
import type { Puente } from "../../puente";
import { explicarActualizar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";

const t = textos.actualizaciones;

type Props = { puente: Puente; github: boolean; alEncontrar: (version: VersionNueva | null) => void; alVer: () => void };

/** La versión instalada y buscar otra a mano. */
export function Version({ puente, github, alEncontrar, alVer }: Props) {
  const [instalada, setInstalada] = useState<string | null>(null);
  const [buscando, setBuscando] = useState(false);
  // `undefined`: no se ha buscado. `null`: no hay otra.
  const [hallada, setHallada] = useState<VersionNueva | null | undefined>();
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    puente.versionInstalada().then(
      (v) => vivo && setInstalada(v),
      (e) => vivo && setError(explicarActualizar(e)),
    );
    return () => void (vivo = false);
  }, [puente]);

  async function buscar() {
    setBuscando(true);
    setError(null);
    setHallada(undefined);
    try {
      const version = await puente.buscarVersion();
      setHallada(version);
      alEncontrar(version);
    } catch (e) {
      setError(explicarActualizar(e));
    } finally {
      setBuscando(false);
    }
  }

  return (
    <>
      {instalada && <p>{t.instalada(instalada)}</p>}
      <Boton disabled={buscando || !github} onClick={() => void buscar()}>
        {buscando ? t.buscando : t.buscar}
      </Boton>
      {!github && <p>{t.sinGitHub}</p>}
      {hallada === null && <p role="status">{t.alDia}</p>}
      {hallada && (
        <>
          <p role="status">{t.nueva(hallada.version)}</p>
          <Boton onClick={alVer}>{t.ver}</Boton>
        </>
      )}
      {error && <p role="alert">{error}</p>}
    </>
  );
}
