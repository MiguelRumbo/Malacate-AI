import { Check, GitMerge, TriangleAlert, Upload } from "lucide-react";
import { useCallback, useEffect, useState, type ReactNode } from "react";
import type { Cambios, Hilo, Juntada, NuevoPull, Salida } from "./contratos";
import type { Puente } from "./puente";
import { Falta } from "./modulos/github/Falta";
import { explicarGitHub } from "./modulos/github/palabras";
import { explicar, textos } from "./textos/es";
import { visible } from "./ui/BloqueGrana";
import { Boton } from "./ui/Boton";
import { Cuenta } from "./ui/Cuenta";
import { Interruptor } from "./ui/Interruptor";
import { Mas } from "./ui/Mas";
import { Pantalla } from "./ui/Pantalla";
import { Radios, Renglon, Tarjeta } from "./ui/Tarjeta";
import "./Entregar.css";

const t = textos.entregar;
const MOSTRADOS = 12;

type Donde = "proyecto" | "github";
/** `cambios`: archivos sin guardar en Git. `adelante`: commits que el proyecto no tiene. */
type Pendiente = { cambios: number; adelante: number | null };

type Props = {
  puente: Puente;
  hilo: Hilo;
  nombre: string;
  conGitHub: boolean;
  /** Para que la IA corrija lo que falle en GitHub. */
  conAgenda: boolean;
  alVolver: () => void;
  /** `null`: subió la rama sin abrir pull request. */
  alPublicado: (numero: number | null, repositorio: string | null) => void;
};

/** Llevar lo de un hilo al proyecto, sin salir del equipo, o a GitHub. Se usa con `key` del hilo. */
export function Entregar({ puente, hilo, nombre, conGitHub, conAgenda, alVolver, alPublicado }: Props) {
  const [donde, setDonde] = useState<Donde>("proyecto");
  /** `undefined` mientras se revisa; `null`, no se pudo saber. */
  const [pendiente, setPendiente] = useState<Pendiente | null | undefined>(undefined);
  const [cambios, setCambios] = useState<Cambios | null>(null);
  const [junta, setJunta] = useState<Juntada | null>(null);
  const [salida, setSalida] = useState<Salida | null>(null);
  const [falta, setFalta] = useState<unknown>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [titulo, setTitulo] = useState(nombre);
  const [cuerpo, setCuerpo] = useState("");
  const [borrador, setBorrador] = useState(true);
  const [revisado, setRevisado] = useState(false);
  const [vigilar, setVigilar] = useState(false);
  const abierto = hilo.situacion === "Abierto";

  useEffect(() => {
    let vivo = true;
    puente.copias(hilo.proyecto).then(
      (copias) => {
        const estado = copias.find((c) => c.carpeta === hilo.copia)?.estado;
        if (vivo) setPendiente(estado?.tipo === "Sana" ? estado.dato : null);
      },
      () => vivo && setPendiente(null),
    );
    puente.cambios(hilo.id, "TodoElHilo").then((c) => vivo && setCambios(c), () => undefined);
    return () => void (vivo = false);
  }, [puente, hilo.id, hilo.proyecto, hilo.copia]);

  // A GitHub solo se le pregunta cuando la persona lo elige.
  const leer = useCallback(() => {
    setFalta(null);
    return puente.githubSalida(hilo.id).then(setSalida, setFalta);
  }, [puente, hilo.id]);
  useEffect(() => {
    if (donde === "github") void leer();
  }, [donde, leer]);

  async function hacer(que: () => Promise<void>, alFallar: (e: unknown) => Promise<void> | void) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await que();
    } catch (e) {
      await alFallar(e);
    }
    setOcupado(false);
  }

  const acabar = (juntar: boolean) =>
    hacer(
      async () => {
        const hecha = juntar ? await puente.juntarHilo(hilo.id) : null;
        setJunta(hecha);
        if (hecha?.choca.length) return;
        if (abierto) await puente.terminarHilo(hilo.id);
        if (!hecha) alVolver();
      },
      (e) => setError(explicar(e)),
    );

  const enGitHub = (que: () => Promise<void>) =>
    hacer(que, async (e) => {
      setError(explicarGitHub(e));
      // Lo que se ve tiene que ser lo que saldría ahora.
      setRevisado(false);
      await leer();
    });

  const publicar = (nuevo: NuevoPull | null) =>
    enGitHub(async () => {
      const numero = await puente.githubPublicar(hilo.id, salida!.commit, nuevo);
      // Ya salió: lo que sigue no puede decir que falló.
      if (numero && vigilar) await puente.encargarPull(hilo.proyecto, hilo.id, numero).catch(() => undefined);
      const repositorio = await puente.entorno(hilo.id).then((e) => e.repositorio, () => null);
      alPublicado(numero, repositorio);
    });

  const nada = pendiente?.cambios === 0 && pendiente.adelante === 0;
  const listo = junta !== null && !junta.choca.length;
  const aGitHub = donde === "github";
  const secretos = salida?.con_secretos ?? [];
  const enPrincipal = !!salida && salida.rama === salida.repositorio.principal;
  const sePuede = !!salida && !enPrincipal && salida.repositorio.puede_publicar;
  const limpio = sePuede && !salida.sin_guardar && (salida.total > 0 || salida.pull !== null) && (!secretos.length || revisado);
  const archivos = aGitHub && salida ? salida.cambios : cambios;

  if (listo)
    return (
      <Pantalla
        sobre={t.sobre(nombre)}
        dato={t.hecho}
        detalle={
          <span className="entregar-hecho">
            <Check className="palomita" size={24} aria-hidden="true" /> {t.listo(junta.archivos, visible(junta.rama))}
          </span>
        }
        acciones={
          <Boton variante="principal" onClick={alVolver}>
            {t.cerrar}
          </Boton>
        }
      />
    );

  const principal: ReactNode = aGitHub ? (
    salida?.sin_guardar && sePuede ? (
      <Boton
        variante="principal"
        disabled={!titulo.trim() || ocupado}
        onClick={() =>
          void enGitHub(async () => {
            await puente.githubGuardar(hilo.id, titulo.trim());
            await leer();
          })
        }
      >
        {t.guardar}
      </Boton>
    ) : (
      <Boton
        variante="principal"
        disabled={!limpio || ocupado || (salida?.pull === null && !titulo.trim())}
        onClick={() => void publicar(salida?.pull === null ? { titulo: titulo.trim(), cuerpo, borrador } : null)}
      >
        <Upload size={16} aria-hidden="true" /> {ocupado ? t.publicando : salida && salida.pull !== null ? t.actualizar(salida.pull) : t.publicar}
      </Boton>
    )
  ) : nada ? (
    abierto && (
      <Boton variante="principal" disabled={ocupado} onClick={() => void acabar(false)}>
        {t.terminar}
      </Boton>
    )
  ) : (
    <Boton variante="principal" disabled={ocupado || pendiente === undefined} onClick={() => void acabar(true)}>
      <GitMerge size={16} aria-hidden="true" /> {ocupado ? t.juntando : t.juntar}
    </Boton>
  );

  return (
    <Pantalla
      sobre={t.sobre(nombre)}
      dato={t.aDonde}
      detalle={cambios ? t.van(cambios.total) : t.nadaSalio}
      acciones={
        <Mas
          grupos={[
            [
              abierto && !nada && pendiente !== undefined && { id: "solo", nombre: t.solo, detalle: t.soloDetalle, apagada: ocupado, alElegir: () => void acabar(false) },
              aGitHub && { id: "rama", nombre: t.soloRama, detalle: t.soloRamaDetalle, apagada: !limpio || ocupado, alElegir: () => void publicar(null) },
            ],
          ]}
        />
      }
    >
      <div className="lado-a-lado crece">
        <Tarjeta
          vidrio="denso"
          className="recorre"
          pie={
            <>
              {principal}
              <Boton disabled={ocupado} onClick={alVolver}>
                {t.cancelar}
              </Boton>
            </>
          }
        >
          <div className="entregar">
            {conGitHub && (
              <Radios
                etiqueta={t.aDonde}
                nombre="entregar"
                disabled={ocupado}
                valor={donde}
                opciones={[
                  { id: "proyecto", nombre: t.conElProyecto, detalle: t.seQueda },
                  { id: "github", nombre: t.pull, detalle: salida?.repositorio.publico ? t.loVenTodos : t.loVeEquipo },
                ]}
                alElegir={(d) => {
                  setError(null);
                  setDonde(d);
                }}
              />
            )}
            {!aGitHub ? (
              <div role="status">
                {junta ? (
                  <>
                    <p>{t.choca(junta.choca.length, visible(junta.rama))}</p>
                    <ul className="entregar-chocan">
                      {junta.choca.slice(0, MOSTRADOS).map((ruta) => (
                        <li key={ruta}>
                          <code>{visible(ruta)}</code>
                        </li>
                      ))}
                      {junta.choca.length > MOSTRADOS && <li>{textos.cambios.primeros(MOSTRADOS, junta.choca.length)}</li>}
                    </ul>
                  </>
                ) : (
                  <p>{pendiente === undefined ? t.revisando : pendiente === null ? t.noSeSabe : nada ? t.nada : t.falta(pendiente.cambios, pendiente.adelante)}</p>
                )}
              </div>
            ) : falta ? (
              <Falta error={falta} alReintentar={() => void leer()} />
            ) : !salida ? (
              <p role="status">{textos.github.leyendo}</p>
            ) : (
              <>
                {secretos.length > 0 && (
                  <div className="entregar-secretos" role="alert">
                    <p>
                      <TriangleAlert size={16} aria-hidden="true" /> <strong>{t.secretos(secretos.length)}</strong>
                    </p>
                    {secretos.map((ruta) => (
                      <code key={ruta} className="comando">
                        {visible(ruta)}
                      </code>
                    ))}
                    <small>{t.secretosDetalle}</small>
                  </div>
                )}
                {secretos.length > 0 && (
                  <Renglon nombre={t.secretosVisto}>
                    <Interruptor etiqueta={t.secretosVisto} encendido={revisado} disabled={ocupado} alCambiar={() => setRevisado(!revisado)} />
                  </Renglon>
                )}
                {enPrincipal ? <p role="alert">{textos.github.errores.RamaPrincipal}</p> : !salida.repositorio.puede_publicar && <p role="alert">{textos.github.errores.SinPermiso}</p>}
                {sePuede && salida.sin_guardar > 0 && <p>{t.sinGuardar(salida.sin_guardar)}</p>}
                <details>
                  <summary>{t.sale(salida.total)}</summary>
                  <p className="apoyo">
                    {salida.repositorio.nombre}, <code>{visible(salida.rama)}</code>
                  </p>
                  <ul className="entregar-commits">
                    {salida.titulos.map((titulo, i) => (
                      <li key={i}>{visible(titulo)}</li>
                    ))}
                  </ul>
                </details>
              </>
            )}
            {error && <p role="alert">{error}</p>}
          </div>
        </Tarjeta>
        {aGitHub && salida ? (
          <Tarjeta titulo={salida.pull === null ? (salida.repositorio.publico ? t.leeranTodos : t.leeraEquipo) : textos.vigia.numero(salida.pull)} className="recorre">
            <div className="entregar">
              {salida.pull === null && (
                <>
                  <input className="entrada" type="text" aria-label={t.titulo} placeholder={t.titulo} value={titulo} maxLength={200} onChange={(e) => setTitulo(e.target.value)} />
                  <textarea className="entrada" aria-label={t.cuerpo} placeholder={t.cuerpoEjemplo} rows={4} value={cuerpo} onChange={(e) => setCuerpo(e.target.value)} />
                </>
              )}
              <div className="lista">
                {salida.pull === null && (
                  <Renglon nombre={t.borrador} detalle={t.borradorDetalle}>
                    <Interruptor etiqueta={t.borrador} encendido={borrador} alCambiar={() => setBorrador(!borrador)} />
                  </Renglon>
                )}
                {conAgenda && (
                  <Renglon nombre={textos.vigia.titulo} detalle={textos.vigia.detalle}>
                    <Interruptor etiqueta={textos.vigia.titulo} encendido={vigilar} alCambiar={() => setVigilar(!vigilar)} />
                  </Renglon>
                )}
              </div>
              <Archivos archivos={salida.cambios} marcados={secretos} />
            </div>
          </Tarjeta>
        ) : (
          <Tarjeta titulo={t.loQueVa} className="recorre">
            {archivos ? <Archivos archivos={archivos} marcados={[]} abiertos /> : <p>{t.revisando}</p>}
          </Tarjeta>
        )}
      </div>
    </Pantalla>
  );
}

function Archivos({ archivos, marcados, abiertos = false }: { archivos: Cambios; marcados: string[]; abiertos?: boolean }) {
  const lista = (
    <ul className="lista entregar-archivos">
      {archivos.archivos.map((a) => (
        <li key={a.ruta} className={marcados.includes(a.ruta) ? "con-secreto" : undefined}>
          <code>{visible(a.ruta)}</code> <Cuenta {...a} />
        </li>
      ))}
      {archivos.total > archivos.archivos.length && <li>{textos.cambios.primeros(archivos.archivos.length, archivos.total)}</li>}
    </ul>
  );
  if (abiertos) return archivos.total ? lista : <p className="apoyo">{textos.cambios.vacio}</p>;
  return (
    <details>
      <summary>{textos.github.archivos(archivos.total)}</summary>
      {lista}
    </details>
  );
}
