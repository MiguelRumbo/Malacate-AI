import { ChevronDown, ChevronUp } from "lucide-react";
import { useEffect, useState } from "react";
import type { Paquete } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { visible } from "../../ui/BloqueGrana";

const t = textos.nudo;

/** El paquete se pide al montar, y solo se monta al abrir. */
function Recibido({ puente, id }: { puente: Puente; id: number }) {
  const [paquete, setPaquete] = useState<Paquete | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [entero, setEntero] = useState(false);
  const [intento, setIntento] = useState(0);

  useEffect(() => {
    let vivo = true;
    setError(null);
    puente.paquete(id).then(
      (p) => vivo && setPaquete(p),
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente, id, intento]);

  if (error)
    return (
      <div className="recibido" role="alert">
        <p>{error}</p>
        <Boton onClick={() => setIntento((n) => n + 1)}>{textos.fallo.reintentar}</Boton>
      </div>
    );
  if (!paquete) return <p className="hilo-nota">{t.abriendo}</p>;
  const filas = [
    [t.objetivo, paquete.objetivo === null ? textos.motores.noDisponible : visible(paquete.objetivo)],
    [t.decisiones, t.delProyecto(paquete.decisiones)],
    ...(paquete.adjuntos ? [[t.adjuntos, t.aSuAlcance(paquete.adjuntos)]] : []),
    [t.codigo, paquete.archivos === null ? textos.motores.noDisponible : t.archivos(paquete.archivos)],
    [t.conversacion, t.turnos(paquete.turnos)],
    [t.noViajo, t.fuera(paquete.omitidos)],
  ];
  return (
    <div className="recibido">
      <dl>
        {filas.map(([nombre, valor]) => (
          <div key={nombre}>
            <dt>{nombre}</dt>
            <dd>{valor}</dd>
          </div>
        ))}
      </dl>
      <p className="hilo-nota">{t.llaves}</p>
      {paquete.texto.includes("«leer_conversacion»") && <p className="hilo-nota">{t.loLee}</p>}
      <button type="button" className="recibido-abrir" aria-expanded={entero} onClick={() => setEntero(!entero)}>
        {t.abrirTexto}
      </button>
      {entero && (
        <>
          <pre tabIndex={0}>{visible(paquete.texto)}</pre>
          <p className="hilo-nota">{t.despues}</p>
        </>
      )}
    </div>
  );
}

/** Una línea que se abre para ver lo que recibió la IA. Sin `paquete` no hay qué abrir. */
export function Nudo({ puente, titulo, cuando, paquete, relevo = false }: { puente: Puente; titulo: string; cuando?: string; paquete: number | null; relevo?: boolean }) {
  const [abierto, setAbierto] = useState(false);
  const Flecha = abierto ? ChevronUp : ChevronDown;
  const frase = (
    <>
      <span>
        <strong>{titulo}</strong> {cuando}
      </span>
      {paquete !== null && <Flecha size={16} aria-hidden="true" />}
    </>
  );
  return (
    <div className={relevo ? "nudo" : "nudo discreto"}>
      {paquete === null ? (
        <p className="nudo-titulo">{frase}</p>
      ) : (
        <button type="button" className="nudo-titulo" aria-expanded={abierto} onClick={() => setAbierto(!abierto)}>
          {frase}
        </button>
      )}
      {abierto && paquete !== null && <Recibido puente={puente} id={paquete} />}
    </div>
  );
}
