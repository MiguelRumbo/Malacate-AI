import { useCallback, useEffect, useState, type FormEvent } from "react";
import type { NuevoPull, Salida } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Cuenta } from "../../ui/Cuenta";
import { Interruptor } from "../../ui/Interruptor";
import { Falta } from "./GitHub";
import { explicarGitHub } from "./palabras";
import "./github.css";

const t = textos.publicar;

type Props = {
  puente: Puente;
  hilo: number;
  nombre: string;
  alVolver: () => void;
  /** `null`: subió la rama sin abrir pull request. */
  alPublicado: (numero: number | null, repositorio: string | null) => void;
};

/** Lo único que saca código de este equipo. Se usa con `key` del hilo. */
export function Publicar({ puente, hilo, nombre, alVolver, alPublicado }: Props) {
  const [salida, setSalida] = useState<Salida | null>(null);
  const [falta, setFalta] = useState<unknown>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [guardarComo, setGuardarComo] = useState(nombre);
  const [titulo, setTitulo] = useState(nombre);
  const [cuerpo, setCuerpo] = useState("");
  const [borrador, setBorrador] = useState(true);
  const [revisado, setRevisado] = useState(false);

  const leer = useCallback(() => {
    setFalta(null);
    return puente.githubSalida(hilo).then(setSalida, setFalta);
  }, [puente, hilo]);
  useEffect(() => void leer(), [leer]);

  async function hacer(que: () => Promise<void>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await que();
    } catch (e) {
      setError(explicarGitHub(e));
      // Lo que se ve tiene que ser lo que saldría ahora.
      setRevisado(false);
      await leer();
    }
    setOcupado(false);
  }

  if (!salida)
    return <div className="github-centro">{falta ? <Falta error={falta} alReintentar={() => void leer()} /> : <p>{textos.github.leyendo}</p>}</div>;
  const { repositorio: repo, cambios, con_secretos: secretos, pull } = salida;
  const enPrincipal = salida.rama === repo.principal;
  const listo = !salida.sin_guardar && !enPrincipal && repo.puede_publicar && (salida.total > 0 || pull !== null) && (!secretos.length || revisado);
  const publicar = (nuevo: NuevoPull | null) => hacer(async () => {
      const numero = await puente.githubPublicar(hilo, salida.commit, nuevo);
      // Ya salió: si esto falla, se ve el del repositorio principal.
      const repositorio = await puente.entorno(hilo).then((e) => e.repositorio, () => null);
      alPublicado(numero, repositorio);
    });
  const guardar = (e: FormEvent) => {
    e.preventDefault();
    void hacer(async () => {
      await puente.githubGuardar(hilo, guardarComo);
      await leer();
    });
  };
  return (
    <div className="publicar">
      <div>
        <Boton onClick={alVolver}>{t.volver}</Boton>
      </div>
      <h1>{t.titulo(visible(nombre))}</h1>
      <p>{t.detalle}</p>
      <dl>
        <dt>{t.aDonde}</dt>
        <dd>
          <strong>{repo.nombre}</strong>, <code>{visible(salida.rama)}</code>
        </dd>
        <dt>{t.quienLoVe}</dt>
        <dd>{repo.publico ? t.todos : t.equipo}</dd>
        <dt>{t.queSale}</dt>
        <dd>
          {t.commits(salida.total)}
          <ul>
            {salida.titulos.map((titulo, i) => (
              <li key={i}>{visible(titulo)}</li>
            ))}
          </ul>
        </dd>
      </dl>
      {salida.sin_guardar > 0 && (
        <form className="publicar-bloque" onSubmit={guardar}>
          <h2>{t.sinGuardar(salida.sin_guardar)}</h2>
          <p>{t.sinGuardarDetalle}</p>
          <label className="campo">
            <span>{t.guardarComo}</span>
            <input type="text" value={guardarComo} maxLength={100} onChange={(e) => setGuardarComo(e.target.value)} />
          </label>
          {error && <p role="alert">{error}</p>}
          <div>
            <Boton type="submit" variante="principal" disabled={!guardarComo.trim() || ocupado}>
              {t.guardar}
            </Boton>
          </div>
        </form>
      )}
      <details className="github-archivos" open={cambios.archivos.length <= 20}>
        <summary>{textos.github.archivos(cambios.total)}</summary>
        <ul>
          {cambios.archivos.map((a) => (
            <li key={a.ruta} className={secretos.includes(a.ruta) ? "con-secreto" : undefined}>
              <code>{visible(a.ruta)}</code> <Cuenta {...a} />
            </li>
          ))}
        </ul>
        {cambios.total > cambios.archivos.length && <p>{textos.cambios.primeros(cambios.archivos.length, cambios.total)}</p>}
      </details>
      {secretos.length > 0 && (
        <div className="publicar-bloque urge" role="alert">
          <h2>{t.secretos(secretos.length)}</h2>
          <p>
            {t.secretosDetalle} <code>{secretos.map(visible).join(", ")}</code>
          </p>
          <label>
            <input type="checkbox" checked={revisado} onChange={(e) => setRevisado(e.target.checked)} /> {t.secretosVisto}
          </label>
        </div>
      )}
      {enPrincipal && <p role="alert">{textos.github.errores.RamaPrincipal}</p>}
      {!repo.puede_publicar && <p role="alert">{textos.github.errores.SinPermiso}</p>}
      {error && !salida.sin_guardar && <p role="alert">{error}</p>}
      {pull !== null ? (
        <div className="github-acciones">
          <Boton variante="principal" disabled={!listo || ocupado} onClick={() => void publicar(null)}>
            {ocupado ? t.publicando : t.actualizar(pull)}
          </Boton>
        </div>
      ) : (
        <form
          onSubmit={(e) => {
            e.preventDefault();
            if (listo && titulo.trim()) void publicar({ titulo: titulo.trim(), cuerpo, borrador });
          }}
        >
          <label className="campo">
            <span>{t.tituloPull}</span>
            <input type="text" value={titulo} maxLength={200} onChange={(e) => setTitulo(e.target.value)} />
          </label>
          <label className="campo">
            <span>{t.cuerpo}</span>
            <textarea rows={5} value={cuerpo} placeholder={t.cuerpoEjemplo} onChange={(e) => setCuerpo(e.target.value)} />
          </label>
          <div className="publicar-borrador">
            <Interruptor etiqueta={t.borrador} encendido={borrador} alCambiar={() => setBorrador(!borrador)} />
            <span>
              {t.borrador} <small>{t.borradorDetalle}</small>
            </span>
          </div>
          <div className="github-acciones">
            <Boton type="submit" variante="principal" disabled={!listo || !titulo.trim() || ocupado}>
              {ocupado ? t.publicando : t.publicarYAbrir}
            </Boton>
            <Boton disabled={!listo || ocupado} onClick={() => void publicar(null)}>
              {t.soloRama}
            </Boton>
          </div>
        </form>
      )}
    </div>
  );
}
