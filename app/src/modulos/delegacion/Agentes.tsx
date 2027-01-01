import { ArrowLeft } from "lucide-react";
import { useEffect, useState } from "react";
import type { Ajustes, Evento, Hilo, Ia } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Tarjeta } from "../../ui/Tarjeta";
import "./delegacion.css";

const t = textos.equipo;
const esfuerzos: Record<string, string> = textos.esfuerzos.nombres;

// shortcut: el motivo se busca en los últimos eventos; si un chat crece más, `hilos` tendrá que darlo aparte.
const CUANTOS = 500;

type Props = {
  marco: Marco;
  alVolver: () => void;
  puente: Puente;
  /** Las IAs del proyecto que se pueden usar ahora. */
  usables: Ia[];
  /** Los del proyecto, con su estado de ahora. */
  hilos: Hilo[];
  nombreDe: (hilo: Hilo) => string;
  nombreModelo: (ia: Ia, id: string | null) => string | null;
  alVer: (hilo: Hilo) => void;
};

const enMarcha = ({ estado }: Hilo) => estado.tipo !== "Listo" && estado.tipo !== "Interrumpido";

function enQueVa({ estado }: Hilo) {
  if (estado.tipo === "Listo") return t.estado.Listo;
  if (estado.tipo !== "Interrumpido") return textos.hilo.estado[estado.tipo];
  if (estado.dato.tipo === "Detenido") return t.estado.Detenido;
  return estado.dato.tipo === "SinCuota" ? t.estado.SinCuota : t.estado.Interrumpido;
}

/** Se usa con `key` del proyecto. */
export function Agentes({ marco, alVolver, puente, usables, hilos, nombreDe, nombreModelo, alVer }: Props) {
  const ayudantes = hilos.filter((h) => h.padre !== null && h.situacion !== "EnPapelera");
  const padres = [...new Set(ayudantes.map((h) => h.padre!))];
  // Cambia cuando hay algo nuevo que leer.
  const clave = ayudantes.map((h) => `${h.id}:${h.padre}:${h.ia}:${h.estado.tipo}`).join();
  const [leidos, setLeidos] = useState<Map<number, Evento[]> | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [intento, setIntento] = useState(0);

  useEffect(() => {
    let vivo = true;
    setError(null);
    const ids = [...padres, ...ayudantes.map((h) => h.id)];
    Promise.all(ids.map(async (id) => [id, await puente.historia(id, null, CUANTOS)] as const)).then(
      (todo) => vivo && setLeidos(new Map(todo)),
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente, clave, intento]);

  return (
    <Pantalla
      {...marco}
      dato={ayudantes.length ? t.titulo : t.ninguno}
      detalle={t.detalle}
      acciones={
        <Boton onClick={alVolver}>
          <ArrowLeft size={16} aria-hidden="true" /> {t.volverAEquipo}
        </Boton>
      }
    >
      <Apagados puente={puente} />
      {error && (
        <div className="vidrio denso aviso-suelto" role="alert">
          {error} <Boton onClick={() => setIntento(intento + 1)}>{textos.fallo.reintentar}</Boton>
        </div>
      )}
      {!ayudantes.length && (
        <Tarjeta>
          <p>{t.vacio}</p>
        </Tarjeta>
      )}
      {ayudantes.length > 0 && !leidos && !error && (
        <Tarjeta>
          <p className="apoyo">{t.cargando}</p>
        </Tarjeta>
      )}
      {padres.map((id) => {
        const padre = hilos.find((h) => h.id === id);
        const nombre = padre ? nombreDe(padre) : textos.necesita.chat;
        return (
          <Tarjeta key={id} titulo={nombre} aria-label={t.de(nombre)}>
            <div className="lista">
              {ayudantes
                .filter((h) => h.padre === id)
                .map((h) => (
                  <Ayudante
                    key={h.id}
                    puente={puente}
                    hilo={h}
                    del={leidos?.get(id) ?? []}
                    suyos={leidos?.get(h.id) ?? []}
                    otras={usables.filter((ia) => ia !== h.ia)}
                    nombreModelo={nombreModelo}
                    alVer={alVer}
                  />
                ))}
            </div>
          </Tarjeta>
        );
      })}
    </Pantalla>
  );
}

type PropsAyudante = {
  puente: Puente;
  hilo: Hilo;
  /** Los eventos de quien lo pidió, y los suyos. */
  del: Evento[];
  suyos: Evento[];
  otras: Ia[];
  nombreModelo: Props["nombreModelo"];
  alVer: (hilo: Hilo) => void;
};

function Ayudante({ puente, hilo, del, suyos, otras, nombreModelo, alVer }: PropsAyudante) {
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const titulo = visible(hilo.titulo ?? "");
  const pedido = del.map((e) => e.contenido).find((c) => c.tipo === "Ayudante" && c.dato.hilo === hilo.id);
  const inicio = suyos.map((e) => e.contenido).filter((c) => c.tipo === "Inicio").at(-1);
  const arranque = inicio?.tipo === "Inicio" ? inicio.dato : null;

  async function hacer(tarea: () => Promise<unknown>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await tarea();
    } catch (e) {
      setError(explicar(e));
    }
    setOcupado(false);
  }

  /** Si terminó solo entre medias, ya no había nada que detener. */
  const detener = () =>
    puente.detener(hilo.id).catch((e) => {
      if ((e as { tipo?: string }).tipo !== "SinTurno") throw e;
    });

  return (
    <article className={`ayudante ${hilo.ia ? `ia-${hilo.ia}` : ""} ${hilo.estado.tipo === "Trabajando" ? "obra" : ""}`} aria-label={titulo}>
      <div className="renglon-texto">
        <h3>{titulo}</h3>
        <small>
          {hilo.ia && (
            <span className="ayudante-ia">
              <span className="punto" aria-hidden="true" /> {[textos.ias[hilo.ia], arranque && nombreModelo(hilo.ia, arranque.modelo)].filter(Boolean).join(", ")}
            </span>
          )}{" "}
          {[
            enQueVa(hilo),
            arranque?.esfuerzo && t.esfuerzo(esfuerzos[arranque.esfuerzo] ?? arranque.esfuerzo),
            pedido?.tipo === "Ayudante" && t.trabajo(textos.tareas[pedido.dato.tarea]),
            pedido?.tipo === "Ayudante" && visible(pedido.dato.por_que),
            arranque?.regla && t.regla(visible(arranque.regla)),
          ]
            .filter(Boolean)
            .join(". ")}
        </small>
        {error && <p role="alert">{error}</p>}
      </div>
      {enMarcha(hilo) && (
        <Boton aria-label={`${t.detener}: ${titulo}`} aria-disabled={ocupado} onClick={() => void hacer(detener)}>
          {t.detener}
        </Boton>
      )}
      {/* Lo que ya terminó no tiene nada que continuar. */}
      {hilo.estado.tipo !== "Listo" && otras.length > 0 && (
        <Menu
          etiqueta={`${t.cambiar}: ${titulo}`}
          rotulo={t.cambiar}
          valor=""
          opciones={otras.map((ia) => ({ id: ia, nombre: textos.ias[ia], ia }))}
          alElegir={(ia) =>
            void hacer(async () => {
              if (enMarcha(hilo)) await detener();
              await puente.continuar(hilo.id, ia as Ia);
            })
          }
        />
      )}
      <Boton aria-label={`${t.abrir}: ${titulo}`} onClick={() => alVer(hilo)}>
        {t.abrir}
      </Boton>
    </article>
  );
}

function Apagados({ puente }: { puente: Puente }) {
  const [ajustes, setAjustes] = useState<Ajustes | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    puente.ajustes().then(
      (a) => vivo && setAjustes(a),
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente]);

  async function encender() {
    if (!ajustes) return;
    const nuevos = { ...ajustes, ayudantes: true };
    setError(null);
    try {
      await puente.cambiarAjustes(nuevos);
      setAjustes(nuevos);
    } catch (e) {
      setError(explicar(e));
    }
  }

  return (
    <>
      {ajustes?.ayudantes === false && (
        <div className="vidrio medio aviso-suelto">
          <p>{t.apagados}</p>
          <Boton onClick={() => void encender()}>{t.encender}</Boton>
        </div>
      )}
      {error && (
        <p className="vidrio denso aviso-suelto" role="alert">
          {error}
        </p>
      )}
    </>
  );
}
