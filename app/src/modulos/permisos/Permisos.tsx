import { Fragment, useState, type ReactNode } from "react";
import type { Respuesta as Resuelta, Solicitud } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { BloqueGrana, visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Mas } from "../../ui/Mas";
import { valorDe } from "./accion";
import { Preguntas } from "./Preguntas";
import "./permisos.css";

const t = textos.permiso;

/** Una lista, si lo que se resuelve es una pregunta. */
type Respuesta = "si" | "no" | "siempre" | "enHilo" | string[][];

type Props = {
  puente: Puente;
  solicitudes: Solicitud[];
  releer: () => Promise<void>;
  /** Cómo se elige con qué contraseña entrar. */
  entrar: (solicitud: Solicitud, dato: { sitio: string; propio: boolean; que: string }, alNegar: () => void) => ReactNode;
  /** Cómo se elige qué ventana prestar. */
  elegirVentana: (solicitud: Solicitud, para: string, alNegar: () => void) => ReactNode;
};

export function Permisos({ puente, solicitudes, releer, entrar, elegirVentana }: Props) {
  const [aviso, setAviso] = useState<string | null>(null);

  /** Devuelve si la solicitud ya quedó fuera de las manos de la persona. */
  async function resolver(id: number, como: Respuesta) {
    setAviso(null);
    try {
      if (Array.isArray(como)) await puente.contestarPregunta(id, como);
      else if (como === "siempre") await puente.permitirSiempre(id);
      else if (como === "enHilo") await puente.permitirProgramas(id);
      else await puente.resolverPermiso(id, como === "si");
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
      {solicitudes.map((s) =>
        s.accion.tipo === "Navegar" && s.accion.dato.paso === "Entrar" ? (
          <Fragment key={s.id}>{entrar(s, s.accion.dato, () => void resolver(s.id, "no"))}</Fragment>
        ) : s.accion.tipo === "Manejar" && s.accion.dato.paso === "Pedir" ? (
          <Fragment key={s.id}>{elegirVentana(s, s.accion.dato.que, () => void resolver(s.id, "no"))}</Fragment>
        ) : (
          <Pendiente key={s.id} solicitud={s} resolver={resolver} />
        ),
      )}
      {aviso && (
        <p className="permiso-aviso" role="alert">
          {aviso}
        </p>
      )}
    </>
  );
}

function Pendiente({ solicitud, resolver }: { solicitud: Solicitud; resolver: (id: number, como: Respuesta) => Promise<boolean> }) {
  const [ocupado, setOcupado] = useState(false);
  async function responder(como: Respuesta) {
    setOcupado(true);
    if (!(await resolver(solicitud.id, como))) setOcupado(false);
  }
  const { accion } = solicitud;
  if (accion.tipo === "Preguntar") return <Preguntas preguntas={accion.dato.preguntas} ocupado={ocupado} alContestar={(r) => void responder(r ?? "no")} />;
  const siempre = t.siempre[accion.tipo === "Conector" || accion.tipo === "Navegar" ? accion.tipo : "Ejecutar"];
  return (
    <BloqueGrana
      titulo={accion.tipo === "Navegar" ? t.navegar[accion.dato.paso] : accion.tipo === "Extension" ? t.extension[accion.dato.paso] : t.titulos[accion.tipo]}
      comando={valorDe(solicitud.accion)}
      nota={visible(solicitud.motivo)}
      acciones={
        <>
          <Boton variante="grana" disabled={ocupado} onClick={() => void responder("si")}>
            {t.permitir}
          </Boton>
          <Boton disabled={ocupado} onClick={() => void responder("no")}>
            {t.negar}
          </Boton>
          <Mas
            etiqueta={t.siempreMas}
            grupos={[
              [
                solicitud.programas.length > 0 && {
                  id: "enHilo",
                  nombre: t.enHilo.nombre(solicitud.programas.map((p) => `«${visible(p)}»`).join(", ")),
                  detalle: t.enHilo.ayuda,
                  apagada: ocupado,
                  alElegir: () => void responder("enHilo"),
                },
                solicitud.recordable && { id: "siempre", ...siempre, detalle: siempre.ayuda, apagada: ocupado, alElegir: () => void responder("siempre") },
              ],
            ]}
          />
        </>
      }
    />
  );
}

/** Lo que queda en la conversación cuando ya se respondió. */
export function LineaPermiso({ solicitud, respuesta, contestado }: { solicitud: Solicitud; respuesta: Resuelta; contestado?: string[][] }) {
  if (solicitud.accion.tipo === "Preguntar")
    return (
      <div className="permiso-linea">
        <span>{contestado ? t.preguntas.contestaste : t.preguntas.sinContestar}</span>
        {solicitud.accion.dato.preguntas.map((p, i) => (
          <p key={i}>
            {visible(p.texto)} {contestado && <strong>{visible(contestado[i]?.join(", ") ?? "")}</strong>}
          </p>
        ))}
      </div>
    );
  return (
    <div className="permiso-linea">
      <span>{t.respuesta[respuesta]}</span>
      <code>{visible(valorDe(solicitud.accion))}</code>
    </div>
  );
}
