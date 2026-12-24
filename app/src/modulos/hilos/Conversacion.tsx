import { ArrowDown } from "lucide-react";
import { useLayoutEffect, useMemo, useRef, useState, type ReactNode } from "react";
import type { Envio, Evento, Hilo, Ia } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { AvisoEstado } from "../../ui/AvisoEstado";
import { Boton } from "../../ui/Boton";
import { CajaEscribir } from "../../ui/CajaEscribir";
import { MensajePersona } from "../../ui/MensajePersona";
import { Riel } from "../../ui/Riel";
import { Interrumpido } from "./Interrumpido";
import { iaDe, Turno, type Props as PropsTurno } from "./Turno";
import { useHilo } from "./useHilo";
import "./hilos.css";

const t = textos.hilo;

type Props = Pick<PropsTurno, "nombreModelo" | "LineaPermiso"> & {
  puente: Puente;
  hilo: Hilo;
  /** La IA del proyecto. */
  ia: Ia;
  /** `null` si esa IA no se puede usar ahora. */
  eleccion: Omit<Envio, "texto"> | null;
  controles: ReactNode;
  permisos: ReactNode;
  hayPermiso: boolean;
  alRevisarIas: () => void;
  borrador: string;
  alEscribir: (texto: string) => void;
};

function porTurnos(eventos: Evento[]) {
  const turnos = new Map<number, Evento[]>();
  for (const evento of eventos) {
    const turno = turnos.get(evento.turno);
    if (turno) turno.push(evento);
    else turnos.set(evento.turno, [evento]);
  }
  return [...turnos];
}

export function Conversacion({ puente, hilo, ia, eleccion, controles, permisos, hayPermiso, ...props }: Props) {
  const { eventos, cola, cargado, error, reintentar, quedan, falloAnteriores, cargarAnteriores, releerCola } = useHilo(puente, hilo.id);
  const turnos = useMemo(() => porTurnos(eventos), [eventos]);
  const [fallo, setFallo] = useState<string | null>(null);
  const [lejos, setLejos] = useState(false);
  const vista = useRef<HTMLDivElement>(null);
  const alFinal = useRef(true);
  const antes = useRef<{ primero?: number; alto: number }>({ alto: 0 });
  const estado = hilo.estado.tipo;
  const enMarcha = estado === "Trabajando" || estado === "EsperaPermiso";
  const vacio = cargado && !eventos.length && !cola.length && !hayPermiso && estado === "Listo";
  const primero = eventos[0]?.numero;

  // Al final, la vista sigue lo nuevo; si la persona subió, no se mueve lo que está leyendo.
  useLayoutEffect(() => {
    const v = vista.current;
    if (!v) return;
    if (alFinal.current) v.scrollTop = v.scrollHeight;
    else if (primero !== antes.current.primero) v.scrollTop += v.scrollHeight - antes.current.alto;
    antes.current = { primero, alto: v.scrollHeight };
  });

  // La vista también cambia de alto sin que cambie la conversación: la caja crece o la ventana se redimensiona.
  useLayoutEffect(() => {
    const v = vista.current;
    if (!v || typeof ResizeObserver === "undefined") return;
    const observador = new ResizeObserver(() => {
      if (alFinal.current) v.scrollTop = v.scrollHeight;
    });
    observador.observe(v);
    return () => observador.disconnect();
  }, []);

  function alDesplazar() {
    const v = vista.current!;
    alFinal.current = v.scrollHeight - v.scrollTop - v.clientHeight < 40;
    antes.current.alto = v.scrollHeight;
    setLejos(!alFinal.current);
    if (quedan && !falloAnteriores && v.scrollTop < 200) void cargarAnteriores();
  }

  function irAlFinal() {
    alFinal.current = true;
    vista.current!.scrollTop = vista.current!.scrollHeight;
    setLejos(false);
  }

  /** `yaPaso` es el error que solo significa que la pantalla iba atrasada. */
  async function pedir(accion: () => Promise<void>, yaPaso?: string) {
    setFallo(null);
    try {
      await accion();
    } catch (e) {
      if ((e as { tipo?: string }).tipo !== yaPaso) setFallo(explicar(e));
    }
  }

  const detener = () => void pedir(() => puente.detener(hilo.id), "SinTurno");

  return (
    <section className={`hilo ${vacio ? "vacio" : ""}`} aria-label={t.conversacion}>
      <p className="solo-lectores" role="status">
        {t.estado[estado]}
      </p>
      <div className="hilo-vista" ref={vista} onScroll={alDesplazar}>
        <div className="hilo-columna">
          {error ? (
            <div className="hilo-fallo" role="alert">
              <p>
                {textos.fallo.cargar} {error}
              </p>
              <Boton onClick={reintentar}>{textos.fallo.reintentar}</Boton>
            </div>
          ) : (
            !cargado && <p className="hilo-nota">{t.cargando}</p>
          )}
          {vacio && (
            <div className="hilo-nuevo">
              <h2>{t.nuevo.titulo}</h2>
              <p>{t.nuevo.detalle}</p>
            </div>
          )}
          {falloAnteriores && (
            <p className="hilo-alerta" role="alert">
              {textos.fallo.anteriores}
            </p>
          )}
          {quedan && <Boton onClick={() => void cargarAnteriores()}>{t.anteriores}</Boton>}
          {turnos.map(([turno, delTurno]) => (
            <Turno key={turno} eventos={delTurno} nombreModelo={props.nombreModelo} LineaPermiso={props.LineaPermiso} />
          ))}
          {/* Siempre montado: el aviso de un permiso no se pierde aunque no quede nada que enseñar. */}
          <Riel ia={iaDe(turnos.at(-1)?.[1] ?? [])} trabajando={estado === "Trabajando"}>
            {permisos}
            {hilo.estado.tipo === "Interrumpido" && (
              <Interrumpido
                motivo={hilo.estado.dato}
                ia={iaDe(turnos.at(-1)?.[1] ?? []) ?? ia}
                hayCola={cola.length > 0}
                alContinuar={() => void pedir(() => puente.continuar(hilo.id))}
              />
            )}
            {cola.map((m) => (
              <MensajePersona
                key={m.id}
                texto={m.envio.texto}
                pie={
                  <Boton
                    onClick={() =>
                      void pedir(async () => {
                        try {
                          await puente.retirar(m.id);
                        } finally {
                          await releerCola();
                        }
                      }, "YaEnviado")
                    }
                  >
                    {textos.cola.noEnviar}
                  </Boton>
                }
              />
            ))}
          </Riel>
        </div>
      </div>

      <div className="hilo-pie">
        {lejos && (
          <Boton className="hilo-al-final" onClick={irAlFinal}>
            <ArrowDown size={14} aria-hidden="true" />
            {t.irAlFinal}
          </Boton>
        )}
        {fallo && (
          <p className="hilo-alerta" role="alert">
            {fallo}
          </p>
        )}
        {eleccion ? (
          <CajaEscribir
            alEnviar={async (texto) => {
              await puente.enviar(hilo.id, { texto, ...eleccion });
              irAlFinal();
            }}
            trabajando={enMarcha}
            alDetener={detener}
            controles={controles}
            estado={estado === "EsperaPermiso" ? t.pausa : estado === "Trabajando" ? t.estado.Trabajando : undefined}
            marcador={estado === "EsperaPermiso" ? textos.caja.marcadorPausa : vacio ? t.nuevo.marcador : undefined}
            explicar={(e) => `${textos.caja.noSeEnvio} ${explicar(e)}`}
            textoInicial={props.borrador}
            alEscribir={props.alEscribir}
          />
        ) : (
          <AvisoEstado
            titulo={t.sinIa(textos.ias[ia])}
            conservado={t.sinIaConservado}
            sigue={t.sinIaSigue}
            ia={ia}
            acciones={
              <>
                {enMarcha && <Boton onClick={detener}>{textos.caja.detener}</Boton>}
                <Boton onClick={props.alRevisarIas}>{textos.proyectos.revisar}</Boton>
              </>
            }
          />
        )}
      </div>
    </section>
  );
}
