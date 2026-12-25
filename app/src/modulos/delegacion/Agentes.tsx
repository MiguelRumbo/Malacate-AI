import { useEffect, useState } from "react";
import type { Ajustes, Evento, Hilo, Ia } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";
import { NombreIa } from "../../ui/NombreIa";
import "./delegacion.css";

const t = textos.equipo;
const esfuerzos: Record<string, string> = textos.esfuerzos.nombres;

// shortcut: el motivo se busca en los últimos eventos; si un chat crece más, `hilos` tendrá que darlo aparte.
const CUANTOS = 500;

type Props = {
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
export function Agentes({ puente, usables, hilos, nombreDe, nombreModelo, alVer }: Props) {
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
    <div className="equipo">
      <h2>{t.titulo}</h2>
      <p>{t.detalle}</p>
      <Apagados puente={puente} />
      {!ayudantes.length && <p>{t.vacio}</p>}
      {error && (
        <div className="equipo-error" role="alert">
          {error} <Boton onClick={() => setIntento(intento + 1)}>{textos.fallo.reintentar}</Boton>
        </div>
      )}
      {ayudantes.length > 0 && !leidos && !error && <p>{t.cargando}</p>}
      {padres.map((id) => {
        const padre = hilos.find((h) => h.id === id);
        const nombre = padre ? nombreDe(padre) : textos.necesita.chat;
        return (
          <section key={id} aria-label={t.de(nombre)}>
            <h3>{nombre}</h3>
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
          </section>
        );
      })}
    </div>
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
    <article className={hilo.ia ? `ayudante ia-${hilo.ia}` : "ayudante"} aria-label={titulo}>
      <h4>{titulo}</h4>
      {hilo.ia && <NombreIa ia={hilo.ia} detalle={arranque && nombreModelo(hilo.ia, arranque.modelo)} />}
      {arranque?.esfuerzo && <small>{t.esfuerzo(esfuerzos[arranque.esfuerzo] ?? arranque.esfuerzo)}</small>}
      {pedido?.tipo === "Ayudante" && (
        <>
          <small>{t.trabajo(textos.tareas[pedido.dato.tarea])}</small>
          <p>{visible(pedido.dato.por_que)}</p>
        </>
      )}
      {arranque?.regla && <p>{t.regla(visible(arranque.regla))}</p>}
      <strong>{enQueVa(hilo)}</strong>
      <div className="equipo-botones">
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
      </div>
      {error && <p role="alert">{error}</p>}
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
        <div className="equipo-aviso">
          <p>{t.apagados}</p>
          <Boton onClick={() => void encender()}>{t.encender}</Boton>
        </div>
      )}
      {error && <p role="alert">{error}</p>}
    </>
  );
}
