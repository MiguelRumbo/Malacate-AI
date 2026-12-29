import { BookOpen, File, Folder, GitBranch, Plug } from "lucide-react";
import { useEffect, useState } from "react";
import type { Conector, Entorno as Datos, Hilo, Ia, Proyecto, Resultado } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hora } from "../../ui/hora";
import { EsteEquipo } from "./EsteEquipo";

const t = textos.entorno;
const A_LA_VISTA = 6;

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  hilo: Hilo;
  /** Las que pueden seguir; las que tienen cuota, primero. */
  relevos: { ia: Ia; conCuota: boolean }[];
  alVerConsumo: () => void;
};

/** Dónde trabaja el hilo y qué han hecho las IAs en el proyecto. Se usa con `key` del hilo. */
export function Entorno({ puente, proyecto, hilo, relevos, alVerConsumo }: Props) {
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
    <div className="entorno">
      <h2>{t.titulo}</h2>
      {error && <p role="alert">{error}</p>}
      <dl>
        <div>
          <dt>
            <Folder size={15} aria-hidden="true" /> {t.carpeta}
          </dt>
          <dd>
            <code>{visible(datos?.repositorio ?? proyecto.carpeta)}</code>
            {hilo.copia && <small title={visible(datos?.carpeta ?? hilo.copia)}>{textos.trabajo.enSuCopia}</small>}
          </dd>
        </div>
        <div>
          <dt>
            <GitBranch size={15} aria-hidden="true" /> {t.rama}
          </dt>
          <dd>
            {!datos ? t.leyendo : !git ? t.sinGit : <code>{git.rama === null ? t.sinRama : visible(git.rama)}</code>}
            {git && <small>{t.cambios(git.cambios)}</small>}
          </dd>
        </div>
        <div>
          <dt>
            <BookOpen size={15} aria-hidden="true" /> {textos.pestanas.contexto}
          </dt>
          <dd>{cuenta ? t.sabe(cuenta.archivos, cuenta.decisiones) : t.leyendo}</dd>
        </div>
        <div>
          <dt>
            <Plug size={15} aria-hidden="true" /> {t.conectores}
          </dt>
          <dd>
            {suyos.length > 0 && suyos.join(", ")}
            {proyecto.reglas.modo === "SinFreno" && ia === "Codex" ? <small>{t.conectoresPropios}</small> : !suyos.length && t.sinConectores}
          </dd>
        </div>
      </dl>
      <Boton onClick={alVerConsumo}>{textos.consumo.verHilo}</Boton>
      <h2>{t.sigue(textos.ias[ia])}</h2>
      {proyecto.reglas.relevo.solo && sigue ? (
        <p className={`ia-${sigue}`}>
          <span className="punto" aria-hidden="true" /> {textos.ias[sigue]}
        </p>
      ) : (
        <p>{!proyecto.reglas.relevo.solo ? t.sigueNadie : otras.length ? t.sigueEspera : t.sigueSola}</p>
      )}
      <h2>{t.resultados}</h2>
      {!resultados && !error && <p>{t.leyendo}</p>}
      {resultados?.length === 0 && <p>{datos && !git ? t.resultadosSinGit : t.sinResultados}</p>}
      <ul>
        {lista?.map((r) => (
          <li key={`${r.hilo} ${r.ruta}`} className={`ia-${r.ia}`}>
            <File size={15} aria-hidden="true" />
            <span title={visible(r.ruta)}>{visible(r.ruta)}</span>
            <small>
              <span className="punto" aria-hidden="true" /> {textos.ias[r.ia]}, {hora(r.cuando / 1000)}
            </small>
          </li>
        ))}
      </ul>
      {resultados && resultados.length > A_LA_VISTA && !todos && <Boton onClick={() => setTodos(true)}>{t.verTodos(resultados.length)}</Boton>}
      <EsteEquipo puente={puente} />
    </div>
  );
}
