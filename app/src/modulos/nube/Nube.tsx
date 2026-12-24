import { ExternalLink } from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import type { Ia, Mandado, PorMandar } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hora } from "../../ui/hora";
import { Pestanas } from "../../ui/Pestanas";
import "./nube.css";

const t = textos.nube;
const TAMANO = { columnas: 80, filas: 24 };

const decir = (e: unknown) => {
  const { tipo, dato } = (e ?? {}) as { tipo?: string; dato?: unknown };
  if (tipo === "Fallo") return visible(String(dato));
  if (tipo === "NoInstalada" || tipo === "NoRecibe" || tipo === "SinPermiso") return t[tipo](textos.ias[dato as Ia]);
  return (tipo && t.errores[tipo]) || explicar(e);
};

type Props = {
  puente: Puente;
  proyecto: number;
  hilo: number;
  nombre: string;
  alVolver: () => void;
  /** La CLI ya corre en la terminal del hilo. */
  alMandado: () => void;
};

/** Mandar un trabajo a la nube de una IA y ver los que ya se mandaron. Se usa con `key` del hilo. */
export function Nube({ puente, proyecto, hilo, nombre, alVolver, alMandado }: Props) {
  const [va, setVa] = useState<PorMandar | null>(null);
  const [falta, setFalta] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [elegida, setElegida] = useState<Ia | null>(null);
  const [encargo, setEncargo] = useState("");
  const [mandados, setMandados] = useState<Mandado[]>([]);

  const leer = useCallback(() => {
    setFalta(null);
    return puente.nubeRevisar(proyecto, hilo).then(setVa, (e) => {
      setVa(null);
      setFalta(decir(e));
    });
  }, [puente, proyecto, hilo]);
  const listar = useCallback(() => puente.nubeMandados(proyecto).then(setMandados, () => {}), [puente, proyecto]);
  useEffect(() => void leer(), [leer]);
  useEffect(() => {
    void listar();
    return puente.escuchar((aviso) => {
      if (aviso.tipo === "Nube" && aviso.dato.proyecto === proyecto) void listar();
    });
  }, [puente, proyecto, listar]);

  const ia = elegida ?? va?.permitidas[0] ?? va?.ias[0] ?? null;
  const permitida = !!ia && !!va?.permitidas.includes(ia);

  async function hacer(que: () => Promise<unknown>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await que();
    } catch (e) {
      setError(decir(e));
    }
    setOcupado(false);
  }

  const permitir = (si: boolean) =>
    void hacer(async () => {
      await puente.nubePermitir(proyecto, ia!, si);
      await leer();
    });

  function mandar(e: FormEvent) {
    e.preventDefault();
    if (!va || !ia || !permitida || !encargo.trim()) return;
    void hacer(async () => {
      try {
        await puente.nubeMandar(proyecto, hilo, { ia, commit: va.commit, encargo }, TAMANO);
      } catch (fallo) {
        // Lo que se ve tiene que ser lo que saldría ahora.
        await leer();
        throw fallo;
      }
      alMandado();
    });
  }

  return (
    <div className="nube">
      <div>
        <Boton onClick={alVolver}>{textos.publicar.volver}</Boton>
      </div>
      <h1>{t.titulo(visible(nombre))}</h1>
      <p>{t.detalle}</p>
      {!va && !falta && <p>{t.leyendo}</p>}
      {falta && (
        <div role="alert" className="nube-falta">
          <p>{falta}</p>
          <Boton onClick={() => void leer()}>{textos.fallo.reintentar}</Boton>
        </div>
      )}
      {va && ia && (
        <form onSubmit={mandar}>
          <Pestanas juntas etiqueta={t.cual} opciones={va.ias.map((id) => ({ id, nombre: textos.ias[id] }))} valor={ia} alElegir={setElegida} />
          <dl>
            <dt>{t.quienRecibe}</dt>
            <dd>{t.empresa(textos.ias[ia], textos.empresas[ia] ?? textos.ias[ia])}</dd>
            <dt>{t.queVa}</dt>
            <dd>
              <strong>{va.repositorio}</strong>, <code>{visible(va.rama)}</code>
              <small>{t.soloEso}</small>
              {va.sin_guardar > 0 && <small>{t.sinGuardar(va.sin_guardar)}</small>}
            </dd>
            <dt>{t.queGasta}</dt>
            <dd>{t.gasto}</dd>
          </dl>
          {!permitida ? (
            <div className="nube-permiso" role="group" aria-label={t.permiso(textos.ias[ia])}>
              <strong>{t.permiso(textos.ias[ia])}</strong>
              <p>{t.permisoDetalle}</p>
              <div>
                <Boton aria-disabled={ocupado} onClick={() => permitir(true)}>
                  {t.permitir}
                </Boton>
              </div>
            </div>
          ) : (
            <>
              <label className="campo">
                <span>{t.encargo}</span>
                <textarea rows={5} maxLength={5000} value={encargo} placeholder={t.ejemplo} onChange={(e) => setEncargo(e.target.value)} />
              </label>
              <small>{t.terminal}</small>
              <div className="nube-botones">
                <Boton type="submit" variante="principal" disabled={!encargo.trim() || ocupado}>
                  {ocupado ? t.mandando : t.mandar(textos.ias[ia])}
                </Boton>
                <Boton aria-disabled={ocupado} onClick={() => permitir(false)}>
                  {t.noPermitir}
                </Boton>
              </div>
            </>
          )}
        </form>
      )}
      {error && <p role="alert">{error}</p>}
      {mandados.length > 0 && (
        <section>
          <h2>{t.mandados}</h2>
          <p>{t.traer}</p>
          <ul>
            {mandados.map((m) => (
              <li key={m.id}>
                <div>
                  <strong>{visible(m.encargo)}</strong>
                  <small>
                    {textos.ias[m.ia]}, {hora(m.cuando / 1000)}, <code>{visible(m.rama)}</code>
                  </small>
                  {!m.enlace && <small>{t.sinEnlace}</small>}
                </div>
                {m.enlace && (
                  <Boton aria-label={`${t.ver}: ${m.encargo}`} onClick={() => void hacer(() => puente.nubeVer(m.id))}>
                    <ExternalLink size={15} aria-hidden="true" /> {t.ver}
                  </Boton>
                )}
                <Boton aria-label={`${t.olvidar}: ${m.encargo}`} title={t.olvidarDetalle} onClick={() => void hacer(() => puente.nubeOlvidar(m.id).then(listar))}>
                  {t.olvidar}
                </Boton>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}
