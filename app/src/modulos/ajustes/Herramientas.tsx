import { Calendar, Container, Database, FlaskConical, GitPullRequest, Globe, Monitor, MousePointerClick, Plug, SquareTerminal, Users, Waypoints, type LucideIcon } from "lucide-react";
import { useEffect, useState } from "react";
import type { Ajustes, EstadoExtension, Extension } from "../../contratos";
import { explicar, explicarEscritorio, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Pantalla } from "../../ui/Pantalla";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import type { DeAjustes } from "./Ajustes";

const t = textos.ajustes.herramientas;

const PROPIAS = {
  github: GitPullRequest,
  capacidades: Plug,
  vista: Globe,
  terminal: SquareTerminal,
  agenda: Calendar,
  pipelines: Waypoints,
  ayudantes: Users,
  comparar: FlaskConical,
  navegador: MousePointerClick,
  escritorio: Monitor,
} satisfies Partial<Record<keyof Ajustes, LucideIcon>>;
const ICONOS: Record<Extension, LucideIcon> = { Docker: Container, Bases: Database };

type Props = DeAjustes & { extensiones: EstadoExtension[]; alCambiarExtensiones: (lista: EstadoExtension[]) => void; alAbrir: (cual: Extension) => void };

/** Lo que Malacate y las IAs pueden usar. Cada una se prende o se apaga aquí y en ningún otro lado. */
export function Herramientas({ puente, marco, valor, guardar, error, extensiones, alCambiarExtensiones, alAbrir }: Props) {
  const [ocupada, setOcupada] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  const [sinEscritorio, setSinEscritorio] = useState<string | null>(null);

  // Si este equipo no se puede manejar, se dice al encenderlo y no a la mitad de un trabajo.
  useEffect(() => {
    setSinEscritorio(null);
    if (!valor.escritorio) return;
    let vivo = true;
    puente.ventanasAbiertas().catch((e) => vivo && setSinEscritorio(explicarEscritorio(e)));
    return () => void (vivo = false);
  }, [puente, valor.escritorio]);

  async function poner(cual: Extension, encendida: boolean) {
    setOcupada(true);
    setFallo(null);
    try {
      await puente.ponerExtension(cual, encendida);
      alCambiarExtensiones(await puente.extensiones());
    } catch (e) {
      setFallo(explicar(e));
    }
    setOcupada(false);
  }

  const propias = Object.keys(PROPIAS) as (keyof typeof PROPIAS)[];
  const encendidas = propias.filter((c) => valor[c]).length + extensiones.filter((e) => e.encendida).length;
  return (
    <Pantalla {...marco} dato={t.encendidas(encendidas)} detalle={t.detalle}>
      <Tarjeta vidrio="denso" className="herramientas">
        <div>
          {propias.map((cual) => {
            const Icono = PROPIAS[cual];
            return (
              <Renglon key={cual} className="casilla" icono={<Icono size={16} aria-hidden="true" />} nombre={t.nombres[cual]} detalle={cual === "escritorio" && sinEscritorio ? sinEscritorio : t.para[cual]}>
                <Interruptor etiqueta={t.nombres[cual]} encendido={valor[cual]} alCambiar={() => guardar({ [cual]: !valor[cual] })} />
              </Renglon>
            );
          })}
          {extensiones.map(({ cual, encendida }) => {
            const Icono = ICONOS[cual];
            return (
              <Renglon key={cual} className="casilla" icono={<Icono size={16} aria-hidden="true" />} nombre={textos.extensiones.nombres[cual]} detalle={textos.extensiones.para[cual]}>
                {encendida && (
                  <Boton className="boton-liso" aria-label={`${textos.extensiones.abrir} ${textos.extensiones.nombres[cual]}`} onClick={() => alAbrir(cual)}>
                    {textos.extensiones.abrir}
                  </Boton>
                )}
                <Interruptor etiqueta={textos.extensiones.nombres[cual]} encendido={encendida} disabled={ocupada} alCambiar={() => void poner(cual, !encendida)} />
              </Renglon>
            );
          })}
        </div>
        {(error ?? fallo) && <p role="alert">{error ?? fallo}</p>}
        <p className="apoyo">{t.siempre}</p>
      </Tarjeta>
    </Pantalla>
  );
}
