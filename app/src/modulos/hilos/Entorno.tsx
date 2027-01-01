import { BookOpen, File, Folder, GitBranch, Plug, Repeat } from "lucide-react";
import { useEffect, useState } from "react";
import type { Conector, Entorno as Datos, Hilo, Ia, Proyecto, Resultado } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hora } from "../../ui/hora";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { EsteEquipo } from "./EsteEquipo";

const t = textos.entorno;
const A_LA_VISTA = 6;

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  hilo: Hilo;
  /** Las que pueden seguir; las que tienen cuota, primero. */
  relevos: { ia: Ia; conCuota: boolean }[];
};

/** Dónde trabaja el hilo y qué han hecho las IAs en el proyecto. Se usa con `key` del hilo. */
export function Entorno({ puente, proyecto, hilo, relevos }: Props) {
  const [datos, setDatos] = useState<Datos | null>(null);
  const [cuenta, setCuenta] = useState<{ archivos: number; decisiones: number } | null>(null);
  const [conectores, setConectores] = useState<Conector[] | null>(null);
  const [resultados, setResultados] = useState<Resultado[] | null>(null);
  const [todos, setTodos] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const estado = hilo.estado.tipo;

  // Se vuelve a leer cada vez que un turno empieza o termina.
  useEffect(() => {
    let vivo = true;
    setError(null);
    const pon =
      <T,>(poner: (valor: T) => void) =>
      (valor: T) =>
        void (vivo && poner(valor));
    const fallo = (e: unknown) => vivo && setError(explicar(e));
    puente.entorno(hilo.id).then(pon(setDatos), fallo);
    puente.conectores(proyecto.id).then(pon(setConectores), fallo);
    puente.resultados(proyecto.id).then(pon(setResultados), fallo);
    Promise.all([puente.adjuntos(proyecto.id), puente.decisiones(proyecto.id)])
      .then(([a, d]) => ({ archivos: a.length, decisiones: d.length }))
      .then(pon(setCuenta), fallo);
    return () => void (vivo = false);
  }, [puente, proyecto.id, hilo.id, estado]);

  const lista = todos ? resultados : resultados?.slice(0, A_LA_VISTA);
  const git = datos?.git;
  const ia = hilo.ia ?? proyecto.reglas.ias[0]!;
  const suyos = conectores?.filter((c) => c.estado.tipo === "Listo" && c.ias.includes(ia)).map((c) => c.ficha.nombre) ?? [];
  const otras = relevos.filter((r) => r.ia !== ia);
  const sigue = otras.find((r) => r.conCuota)?.ia;
  return (
    <div className="lado-a-lado entorno">
      <Tarjeta vidrio="denso" titulo={t.titulo}>
        {error && <p role="alert">{error}</p>}
        <div className="lista recorre">
          <Renglon icono={<Folder size={16} aria-hidden="true" />} nombre={<code>{visible(datos?.repositorio ?? proyecto.carpeta)}</code>} detalle={hilo.copia ? <span title={visible(datos?.carpeta ?? hilo.copia)}>{textos.trabajo.enSuCopia}</span> : t.carpeta} />
          <Renglon
            icono={<GitBranch size={16} aria-hidden="true" />}
            nombre={!datos ? t.leyendo : !git ? t.sinGit : git.rama === null ? t.sinRama : <code>{visible(git.rama)}</code>}
            detalle={git ? t.cambios(git.cambios) : t.rama}
          />
          <Renglon icono={<BookOpen size={16} aria-hidden="true" />} nombre={cuenta ? t.sabe(cuenta.archivos, cuenta.decisiones) : t.leyendo} detalle={textos.pestanas.contexto} />
          <Renglon
            icono={<Plug size={16} aria-hidden="true" />}
            nombre={suyos.length ? suyos.join(", ") : t.sinConectores}
            detalle={proyecto.reglas.modo === "SinFreno" && ia === "Codex" ? t.conectoresPropios : t.conectores}
          />
          <Renglon
            icono={<Repeat size={16} aria-hidden="true" />}
            nombre={proyecto.reglas.relevo.solo && sigue ? textos.ias[sigue] : !proyecto.reglas.relevo.solo ? t.sigueNadie : otras.length ? t.sigueEspera : t.sigueSola}
            detalle={t.sigue(textos.ias[ia])}
          />
        </div>
      </Tarjeta>
      <div className="entorno-lado">
        <EsteEquipo puente={puente} />
        <Tarjeta titulo={t.resultados}>
          {!resultados && !error && <p className="apoyo">{t.leyendo}</p>}
          {resultados?.length === 0 && <p className="apoyo">{datos && !git ? t.resultadosSinGit : t.sinResultados}</p>}
          <ul className="lista recorre">
            {lista?.map((r) => (
              <li key={`${r.hilo} ${r.ruta}`} className={`ia-${r.ia} renglon`}>
                <File size={16} aria-hidden="true" />
                <span className="entorno-ruta" title={visible(r.ruta)}>
                  {visible(r.ruta)}
                </span>
                <small>
                  <span className="punto" aria-hidden="true" /> {textos.ias[r.ia]}, {hora(r.cuando / 1000)}
                </small>
              </li>
            ))}
          </ul>
          {resultados && resultados.length > A_LA_VISTA && !todos && (
            <div>
              <Boton onClick={() => setTodos(true)}>{t.verTodos(resultados.length)}</Boton>
            </div>
          )}
        </Tarjeta>
      </div>
    </div>
  );
}
