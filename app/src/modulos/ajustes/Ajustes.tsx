import { useEffect, useState, type ReactNode } from "react";
import type { Ajustes as Valores, VersionNueva } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, explicarEscritorio, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Pestanas } from "../../ui/Pestanas";
import { Respaldos } from "./Respaldos";
import { Version } from "./Version";
import "./ajustes.css";

const t = textos.ajustes;
const PARTES = (["hilos", "ias", "github", "apariencia", "contrasenas", "datos", "version"] as const).map((id) => ({ id, nombre: t.partes[id] }));
const APARIENCIAS = (["Sistema", "Clara", "Oscura"] as const).map((id) => ({ id, nombre: t.apariencias[id] }));

const FONDOS = (["Tejido", "Liso"] as const).map((id) => ({ id, nombre: t.fondos[id] }));
const PESADOS = [0, 1, 2, 3, 4].map((n) => ({ id: String(n), nombre: n ? t.porVez(n) : t.sinTurnos }));
const A_LA_VEZ = [1, 2, 3, 4, 5, 6, 7, 8].map((n) => ({ id: String(n), nombre: String(n) }));

type Props = {
  puente: Puente;
  alVolver: () => void;
  /** Ya se guardó un cambio que se ve en toda la app. */
  alCambiar: (ajustes: Valores) => void;
  empieza: "hilos" | "ias";
  /** El que está elegido en la barra. */
  proyecto: string | undefined;
  alVerProyecto: () => void;
  contrasenas: ReactNode;
  /** La guía para instalar las IAs. */
  ias: ReactNode;
  /** Lo que dio «Buscar ahora». */
  alEncontrar: (version: VersionNueva | null) => void;
  alVerVersion: () => void;
};

/** Los de toda la app. Los de un proyecto están en `AjustesProyecto`. */
export function Ajustes({ puente, alVolver, alCambiar, empieza, proyecto, alVerProyecto, contrasenas, ias, alEncontrar, alVerVersion }: Props) {
  const [parte, setParte] = useState<(typeof PARTES)[number]["id"]>(empieza);
  return (
    <div className="ajustes">
      <div>
        <Boton onClick={alVolver}>{textos.motores.volver}</Boton>
      </div>
      <h1>{t.titulo}</h1>
      <p>{t.detalle}</p>
      {proyecto && (
        <div>
          <Boton onClick={alVerProyecto}>{t.verProyecto(proyecto)}</Boton>
        </div>
      )}
      <Pestanas etiqueta={t.titulo} opciones={PARTES} valor={parte} alElegir={setParte} />
      {parte === "ias" && ias}
      {parte === "contrasenas" && contrasenas}
      {parte === "datos" && <Respaldos puente={puente} />}
      {parte !== "ias" && parte !== "datos" && parte !== "contrasenas" && <Generales puente={puente} parte={parte} alCambiar={alCambiar} alEncontrar={alEncontrar} alVerVersion={alVerVersion} />}
    </div>
  );
}

/** Lo que vale para toda la app. */
function Generales({
  puente,
  parte,
  alCambiar,
  alEncontrar,
  alVerVersion,
}: Pick<Props, "puente" | "alCambiar" | "alEncontrar" | "alVerVersion"> & { parte: "hilos" | "github" | "apariencia" | "version" }) {
  const [valor, setValor] = useState<Valores | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [sinEscritorio, setSinEscritorio] = useState<string | null>(null);

  // Si este equipo no se puede manejar, se dice al encenderlo y no a la mitad de un trabajo.
  const conEscritorio = parte === "github" && !!valor?.escritorio;
  useEffect(() => {
    setSinEscritorio(null);
    if (!conEscritorio) return;
    let vivo = true;
    puente.ventanasAbiertas().catch((e) => vivo && setSinEscritorio(explicarEscritorio(e)));
    return () => void (vivo = false);
  }, [puente, conEscritorio]);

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
      alCambiar(nuevo);
    } catch (e) {
      setValor(antes);
      setError(explicar(e));
    }
  }

  return (
    <section>
      <h2>{{ hilos: t.aLaVez, github: "GitHub", apariencia: t.colores, version: t.partes.version }[parte]}</h2>
      {parte !== "version" && <p>{{ hilos: t.aLaVezDetalle, github: t.githubDetalle, apariencia: t.coloresDetalle }[parte]}</p>}
      {valor && parte === "version" && (
        <>
          <Version puente={puente} github={valor.github} alEncontrar={alEncontrar} alVer={alVerVersion} />
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={textos.actualizaciones.sola} encendido={valor.buscar_versiones} alCambiar={() => void guardar({ buscar_versiones: !valor.buscar_versiones })} />
            <span>{textos.actualizaciones.sola}</span>
          </div>
          <p>{textos.actualizaciones.solaDetalle}</p>
        </>
      )}
      {valor && parte === "github" && (
        <>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.github} encendido={valor.github} alCambiar={() => void guardar({ github: !valor.github })} />
            <span>{t.github}</span>
          </div>
          <h2>{t.vistaTitulo}</h2>
          <p>{t.vistaDetalle}</p>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.vista} encendido={valor.vista} alCambiar={() => void guardar({ vista: !valor.vista })} />
            <span>{t.vista}</span>
          </div>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.navegador} encendido={valor.navegador} alCambiar={() => void guardar({ navegador: !valor.navegador })} />
            <span>{t.navegador}</span>
          </div>
          <p>{t.navegadorDetalle}</p>
          <h2>{t.escritorioTitulo}</h2>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.escritorio} encendido={valor.escritorio} alCambiar={() => void guardar({ escritorio: !valor.escritorio })} />
            <span>{t.escritorio}</span>
          </div>
          <p>{t.escritorioDetalle}</p>
          {sinEscritorio && <p role="alert">{sinEscritorio}</p>}
          <h2>{t.nubeTitulo}</h2>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.nube} encendido={valor.nube} alCambiar={() => void guardar({ nube: !valor.nube })} />
            <span>{t.nube}</span>
          </div>
          <p>{t.nubeDetalle}</p>
        </>
      )}
      {valor && parte === "hilos" && (
        <Pestanas juntas etiqueta={t.aLaVez} opciones={A_LA_VEZ} valor={String(valor.hilos_a_la_vez)} alElegir={(n) => void guardar({ hilos_a_la_vez: Number(n) })} />
      )}
      {valor && parte === "hilos" && (
        <>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.avisar} encendido={valor.avisar} alCambiar={() => void guardar({ avisar: !valor.avisar })} />
            <span>{t.avisar}</span>
          </div>
          <p>{t.avisarDetalle}</p>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.segundoPlano} encendido={valor.segundo_plano} alCambiar={() => void guardar({ segundo_plano: !valor.segundo_plano })} />
            <span>{t.segundoPlano}</span>
          </div>
          <p>{t.segundoPlanoDetalle}</p>
          <h3>{t.pesados}</h3>
          <p>{t.pesadosDetalle}</p>
          <Pestanas juntas etiqueta={t.pesados} opciones={PESADOS} valor={String(valor.pesados_a_la_vez)} alElegir={(n) => void guardar({ pesados_a_la_vez: Number(n) })} />
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.ayudantes} encendido={valor.ayudantes} alCambiar={() => void guardar({ ayudantes: !valor.ayudantes })} />
            <span>{t.ayudantes}</span>
          </div>
          <p>{t.ayudantesDetalle}</p>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.contar} encendido={valor.contar_cada_hilo} alCambiar={() => void guardar({ contar_cada_hilo: !valor.contar_cada_hilo })} />
            <span>{t.contar}</span>
          </div>
          <p>{t.contarDetalle}</p>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.comparar} encendido={valor.comparar} alCambiar={() => void guardar({ comparar: !valor.comparar })} />
            <span>{t.comparar}</span>
          </div>
          <p>{t.compararDetalle}</p>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.pipelines} encendido={valor.pipelines} alCambiar={() => void guardar({ pipelines: !valor.pipelines })} />
            <span>{t.pipelines}</span>
          </div>
          <p>{t.pipelinesDetalle}</p>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.capacidades} encendido={valor.capacidades} alCambiar={() => void guardar({ capacidades: !valor.capacidades })} />
            <span>{t.capacidades}</span>
          </div>
          <p>{t.capacidadesDetalle}</p>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.agenda} encendido={valor.agenda} alCambiar={() => void guardar({ agenda: !valor.agenda })} />
            <span>{t.agenda}</span>
          </div>
          <p>{t.agendaDetalle}</p>
          <div className="ajustes-interruptor">
            <Interruptor etiqueta={t.terminal} encendido={valor.terminal} alCambiar={() => void guardar({ terminal: !valor.terminal })} />
            <span>{t.terminal}</span>
          </div>
          <p>{t.terminalDetalle}</p>
        </>
      )}
      {valor && parte === "apariencia" && (
        <Pestanas juntas etiqueta={t.colores} opciones={APARIENCIAS} valor={valor.apariencia} alElegir={(apariencia) => void guardar({ apariencia })} />
      )}
      {valor && parte === "apariencia" && (
        <>
          <h2>{t.fondo}</h2>
          <p>{t.fondoDetalle}</p>
          <Pestanas juntas etiqueta={t.fondo} opciones={FONDOS} valor={valor.fondo} alElegir={(fondo) => void guardar({ fondo })} />
        </>
      )}
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
