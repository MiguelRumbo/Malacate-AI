import { FolderPlus, ShieldCheck, ShieldOff, Trash2 } from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import type { Comprobado, Conector, Nivel, Proteccion, Proyecto, Restricciones } from "../../contratos";
import type { Puente } from "../../puente";
import { explicarAislamiento, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { hora } from "../../ui/hora";
import "../../ui/Campo.css";
import "./aislamiento.css";

const t = textos.aislamiento;
const NIVELES: Nivel[] = ["SoloMirar", "Cerrado", "Protegido", "Abierto"];

type Props = { puente: Puente; proyecto: Proyecto; alCambiar: (proteccion: Proteccion) => void };

/** Hasta dónde alcanza lo que corre en un proyecto, por el sistema y no por texto. Se usa con `key` del proyecto. */
export function Aislamiento({ puente, proyecto, alCambiar }: Props) {
  const [estado, setEstado] = useState<Proteccion | null>(null);
  const [tapados, setTapados] = useState<string[] | null>(null);
  const [conectores, setConectores] = useState<Conector[]>([]);
  const [probado, setProbado] = useState<Comprobado[] | null>(null);
  const [ocupado, setOcupado] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { id } = proyecto;

  useEffect(() => {
    let vivo = true;
    const si =
      <T,>(poner: (valor: T) => void) =>
      (valor: T) =>
        void (vivo && poner(valor));
    puente.aislamiento(id).then(si(setEstado), (e) => vivo && setError(explicarAislamiento(e)));
    puente.archivosTapados(id).then(si(setTapados), () => vivo && setTapados(null));
    puente.conectores(id).then(si(setConectores), () => undefined);
    return () => void (vivo = false);
  }, [puente, id]);

  const pedir = useCallback(async (que: string, accion: () => Promise<void>) => {
    setOcupado(que);
    setError(null);
    try {
      await accion();
    } catch (e) {
      setError(explicarAislamiento(e));
    }
    setOcupado(null);
  }, []);

  if (!estado) return error ? <p role="alert">{error}</p> : <p>{textos.hilo.cargando}</p>;
  const { restricciones, nivel, soporte } = estado;
  const real = soporte.tipo === "Real";
  const cerrado = nivel !== "Abierto";

  const guardar = (cambio: Partial<Restricciones>) =>
    pedir(t.guardando, async () => {
      const nuevo = await puente.cambiarAislamiento(id, { ...restricciones, ...cambio });
      setEstado(nuevo);
      setProbado(null);
      alCambiar(nuevo);
      setTapados(await puente.archivosTapados(id).catch(() => null));
    });
  const lista = (campo: "leer" | "escribir" | "sitios" | "variables" | "a_la_vista") => ({
    valores: restricciones[campo],
    ocupado: ocupado !== null,
    alGuardar: (valores: string[]) => guardar({ [campo]: valores }),
  });
  const elegir = async () => puente.elegirCarpeta();

  return (
    <div className="aislamiento">
      <p>{t.detalle(proyecto.nombre)}</p>
      {error && <p role="alert">{error}</p>}
      <p className="aislamiento-soporte" data-real={real && cerrado}>
        {real && cerrado ? <ShieldCheck size={16} aria-hidden="true" /> : <ShieldOff size={16} aria-hidden="true" />}
        {!real ? t.sinSoporte(soporte.dato) : cerrado ? t.conSoporte(soporte.dato) : t.abierto}
      </p>
      {cerrado && estado.sin_ellas.map(([ia, porQue]) => <p key={ia}>{t.sinElla(ia, porQue)}</p>)}

      <fieldset className="aislamiento-niveles" disabled={ocupado !== null}>
        <legend>{t.modo}</legend>
        {NIVELES.map((uno) => (
          <label key={uno}>
            <input type="radio" name="nivel" checked={nivel === uno} disabled={!real && uno !== "Abierto"} onChange={() => void guardar({ nivel: uno })} />
            <span>
              <strong>{t.niveles[uno].nombre}</strong>
              <small>{t.niveles[uno].detalle}</small>
            </span>
          </label>
        ))}
      </fieldset>

      <section>
        <h2>{t.comprobar}</h2>
        <p>{t.comprobarDetalle}</p>
        <Boton disabled={ocupado !== null} onClick={() => void pedir(t.comprobando, async () => setProbado(await puente.comprobarAislamiento(id)))}>
          {ocupado === t.comprobando ? t.comprobando : t.comprobar}
        </Boton>
        {probado && (
          <ul className="aislamiento-pruebas" aria-label={t.resultado}>
            {probado.map((p) => (
              <li key={p.que} data-mal={p.debia && !p.bloqueado}>
                <span>{t.trucos[p.que]}</span>
                <strong>{p.bloqueado ? t.bloqueado : p.debia ? t.paso : t.permitido}</strong>
                {p.detalle && <small>{visible(p.detalle)}</small>}
              </li>
            ))}
          </ul>
        )}
      </section>

      {cerrado && (
        <>
          <section>
            <h2>{t.abrirMas}</h2>
            <p>{nivel === "SoloMirar" ? t.abrirMasMirar : t.abrirMasDetalle}</p>
            <Lista {...lista("leer")} nombre={t.leer} marcador={t.marcadorRuta} alElegir={elegir} />
            {nivel !== "SoloMirar" && <Lista {...lista("escribir")} nombre={t.escribir} marcador={t.marcadorRuta} alElegir={elegir} />}
            {nivel === "Cerrado" && <Lista {...lista("sitios")} nombre={t.sitios} marcador="api.ejemplo.com" />}
            {nivel !== "SoloMirar" && (
              <Lista
                nombre={t.puertos}
                marcador="5432"
                valores={restricciones.puertos.map(String)}
                ocupado={ocupado !== null}
                alGuardar={(v) => guardar({ puertos: v.map(Number).filter((n) => Number.isInteger(n) && n > 0 && n < 65_536) })}
              />
            )}
            <Lista {...lista("variables")} nombre={t.variables} marcador="MI_VARIABLE" />
          </section>

          <section>
            <h2>{t.tapados}</h2>
            <p>{t.tapadosDetalle}</p>
            {tapados?.length === 0 && restricciones.a_la_vista.length === 0 && <p>{t.sinTapados}</p>}
            <ul className="aislamiento-lista">
              {[...(tapados ?? []), ...restricciones.a_la_vista].map((ruta) => {
                const visto = restricciones.a_la_vista.includes(ruta);
                return (
                  <li key={ruta}>
                    <code>{visible(ruta)}</code>
                    <Interruptor
                      etiqueta={t.dejarVer(visible(ruta))}
                      encendido={visto}
                      alCambiar={() => void guardar({ a_la_vista: visto ? restricciones.a_la_vista.filter((r) => r !== ruta) : [...restricciones.a_la_vista, ruta] })}
                    />
                  </li>
                );
              })}
            </ul>
          </section>

          {conectores.length > 0 && (
            <section>
              <h2>{t.conectores}</h2>
              <p>{t.conectoresDetalle}</p>
              <ul className="aislamiento-lista">
                {conectores.map(({ id: suyo, ficha }) => {
                  const libre = restricciones.conectores_libres.includes(suyo);
                  return (
                    <li key={suyo}>
                      <span>
                        {visible(ficha.nombre)} <small>{libre ? t.conectorLibre : t.conectorDentro}</small>
                      </span>
                      <Interruptor
                        etiqueta={t.liberar(visible(ficha.nombre))}
                        encendido={libre}
                        alCambiar={() => void guardar({ conectores_libres: libre ? restricciones.conectores_libres.filter((c) => c !== suyo) : [...restricciones.conectores_libres, suyo] })}
                      />
                    </li>
                  );
                })}
              </ul>
            </section>
          )}

          {estado.intentos.length > 0 && (
            <section>
              <h2>{t.intentos}</h2>
              <p>{t.intentosDetalle}</p>
              <ul className="aislamiento-lista">
                {estado.intentos.map((i) => (
                  <li key={i.que}>
                    <code>{visible(i.que)}</code>
                    <small>{t.veces(i.veces, hora(i.ultimo / 1000))}</small>
                  </li>
                ))}
              </ul>
            </section>
          )}
        </>
      )}

      <Aws puente={puente} proyecto={proyecto} ocupado={ocupado !== null} pedir={pedir} />

      <section>
        <h2>{t.expuesto}</h2>
        <ul className="aislamiento-expuesto">
          {t.expuestos.map((algo) => (
            <li key={algo}>{algo}</li>
          ))}
        </ul>
      </section>
    </div>
  );
}

type PropsLista = { nombre: string; marcador: string; valores: string[]; ocupado: boolean; alGuardar: (valores: string[]) => Promise<void>; alElegir?: () => Promise<string | null> };

function Lista({ nombre, marcador, valores, ocupado, alGuardar, alElegir }: PropsLista) {
  const [nuevo, setNuevo] = useState("");
  const agregar = (valor: string | null) => {
    const limpio = valor?.trim();
    if (!limpio || valores.includes(limpio)) return;
    void alGuardar([...valores, limpio]).then(() => setNuevo(""));
  };
  return (
    <form
      className="aislamiento-abrir"
      onSubmit={(e: FormEvent) => {
        e.preventDefault();
        agregar(nuevo);
      }}
    >
      <label className="campo">
        <span>{nombre}</span>
        <input type="text" spellCheck={false} placeholder={marcador} value={nuevo} onChange={(e) => setNuevo(e.target.value)} />
      </label>
      <Boton type="submit" aria-label={t.agregarA(nombre)} disabled={ocupado || !nuevo.trim()}>
        {t.agregar}
      </Boton>
      {alElegir && (
        <Boton aria-label={t.elegirPara(nombre)} title={t.elegir} disabled={ocupado} onClick={() => void alElegir().then(agregar)}>
          <FolderPlus size={15} aria-hidden="true" />
        </Boton>
      )}
      {valores.length > 0 && (
        <ul className="aislamiento-lista">
          {valores.map((valor) => (
            <li key={valor}>
              <code>{visible(valor)}</code>
              <Boton aria-label={t.quitar(visible(valor))} disabled={ocupado} onClick={() => void alGuardar(valores.filter((v) => v !== valor))}>
                <Trash2 size={15} aria-hidden="true" />
              </Boton>
            </li>
          ))}
        </ul>
      )}
    </form>
  );
}

/** Lo que la persona ya hacía a mano: un contenedor con claves de solo lectura, conectado como MCP. */
function Aws({ puente, proyecto, ocupado, pedir }: { puente: Puente; proyecto: Proyecto; ocupado: boolean; pedir: (que: string, accion: () => Promise<void>) => Promise<void> }) {
  const [carpeta, setCarpeta] = useState<string | null>(null);
  const [region, setRegion] = useState("us-east-1");
  const [hecho, setHecho] = useState(false);
  const crear = (e: FormEvent) => {
    e.preventDefault();
    void pedir(t.guardando, async () => {
      const argumentos = await puente.contenedorDeAws(region.trim());
      await puente.crearConector(proyecto.id, { nombre: t.aws.nombre, para_que: t.aws.paraQue, programa: "docker", argumentos, variables: [] }, proyecto.reglas.ias);
      setHecho(true);
    });
  };
  return (
    <section>
      <h2>{t.aws.titulo}</h2>
      <p>{t.aws.detalle}</p>
      <ol className="aislamiento-expuesto">
        {t.aws.pasos.map((paso) => (
          <li key={paso}>{paso}</li>
        ))}
      </ol>
      <form className="aislamiento-abrir" onSubmit={crear}>
        <Boton disabled={ocupado} onClick={() => void puente.elegirCarpeta().then((c) => c && setCarpeta(c))}>
          {t.aws.elegir}
        </Boton>
        {carpeta && <code>{visible(carpeta)}</code>}
        <label className="campo">
          <span>{t.aws.region}</span>
          <input type="text" spellCheck={false} value={region} onChange={(e) => setRegion(e.target.value)} />
        </label>
        <Boton type="submit" disabled={ocupado || !carpeta || !region.trim()}>
          {t.aws.crear}
        </Boton>
      </form>
      {hecho && <p role="status">{t.aws.hecho}</p>}
    </section>
  );
}

/** Junto al nombre del proyecto: cómo está de verdad, no lo que se le pidió a la IA. */
export function Escudo({ proteccion, alAbrir }: { proteccion: Proteccion; alAbrir: () => void }) {
  const { nivel, no_abren } = proteccion;
  // La que aquí no se abre no se salta nada.
  const sin_ellas = proteccion.sin_ellas.filter(([ia]) => !no_abren.some(([cual]) => cual === ia));
  const cerrado = nivel !== "Abierto";
  const nombre = cerrado ? t.niveles[nivel].nombre : t.sinBloqueo;
  const parte = cerrado && sin_ellas.length > 0;
  return (
    <Boton className="aislamiento-escudo" data-abierto={!cerrado || parte} title={t.escudo(nombre)} onClick={alAbrir}>
      {cerrado ? <ShieldCheck size={16} aria-hidden="true" /> : <ShieldOff size={16} aria-hidden="true" />}
      {parte ? t.menos(nombre, sin_ellas.map(([ia]) => ia).join(", ")) : nombre}
    </Boton>
  );
}
