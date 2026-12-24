import { useState } from "react";
import type { Respuesta, Solicitud } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { BloqueGrana, visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { valorDe } from "./accion";
import "./permisos.css";

const t = textos.permiso;

type Props = { puente: Puente; solicitudes: Solicitud[]; releer: () => Promise<void> };

export function Permisos({ puente, solicitudes, releer }: Props) {
  const [aviso, setAviso] = useState<string | null>(null);

  /** Devuelve si la solicitud ya quedó fuera de las manos de la persona. */
  async function resolver(id: number, permitir: boolean) {
    setAviso(null);
    try {
      await puente.resolverPermiso(id, permitir);
    } catch (error) {
      const tipo = (error as { tipo?: string }).tipo;
      if (tipo !== "Vencida" && tipo !== "YaResuelta" && tipo !== "NoExiste") {
        setAviso(t.noSeGuardo);
        return false;
      }
      setAviso(t.yaNo);
    }
    await releer().catch((error) => setAviso(explicar(error)));
    return true;
  }

  return (
    <>
      {/* La llave por solicitud evita que el foco de un botón pase a la siguiente. */}
      {solicitudes.map((s) => (
        <Pendiente key={s.id} solicitud={s} resolver={resolver} />
      ))}
      {aviso && (
        <p className="permiso-aviso" role="alert">
          {aviso}
        </p>
      )}
    </>
  );
}

function Pendiente({ solicitud, resolver }: { solicitud: Solicitud; resolver: (id: number, permitir: boolean) => Promise<boolean> }) {
  const [ocupado, setOcupado] = useState(false);
  async function responder(permitir: boolean) {
    setOcupado(true);
    if (!(await resolver(solicitud.id, permitir))) setOcupado(false);
  }
  return (
    <BloqueGrana
      titulo={t.titulos[solicitud.accion.tipo]}
      comando={valorDe(solicitud.accion)}
      nota={visible(solicitud.motivo)}
      acciones={
        <>
          <Boton variante="grana" disabled={ocupado} onClick={() => void responder(true)}>
            {t.permitir}
          </Boton>
          <Boton disabled={ocupado} onClick={() => void responder(false)}>
            {t.negar}
          </Boton>
        </>
      }
    >
      {t.detalle}
    </BloqueGrana>
  );
}

/** Lo que queda en la conversación cuando ya se respondió. */
export function LineaPermiso({ solicitud, respuesta }: { solicitud: Solicitud; respuesta: Respuesta }) {
  return (
    <div className="permiso-linea">
      <span>{t.respuesta[respuesta]}</span>
      <code>{visible(valorDe(solicitud.accion))}</code>
    </div>
  );
}
