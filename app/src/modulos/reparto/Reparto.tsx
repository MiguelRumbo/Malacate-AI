import { ArrowDown, ArrowLeft, ArrowUp, Pencil, Plus, Power, Sparkles, Trash2, X } from "lucide-react";
import { useState, type FormEvent, type ReactNode } from "react";
import type { Ia, Preferencia, Proyecto, ReglaDeReparto, Tarea } from "../../contratos";
import type { Motor, Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Mas } from "../../ui/Mas";
import { Asa } from "../../ui/Asa";
import { enOtroLugar } from "../../ui/levantar";
import { Pliega } from "../../ui/Pliega";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { Balance } from "./Balance";
import "./reparto.css";

const t = textos.quien;
const TAREAS = Object.keys(textos.tareas) as Tarea[];
/** La familia que solo trabaja si la persona la pide. */
const APARTE = "fable";

type Props = {
  marco: Marco;
  puente: Puente;
  proyecto: Proyecto;
  motores: Motor[] | null;
  nombreModelo: (ia: Ia, id: string | null) => string | null;
  alGuardado: (proyecto: Proyecto) => void;
  alVolver: () => void;
  alVerAprendido: () => void;
  /** El relevo y lo aprendido, abajo. */
  children: ReactNode;
};

/** Se usa con `key` del proyecto. */
export function Reparto({ marco, puente, proyecto, motores, nombreModelo, alGuardado, alVolver, alVerAprendido, children }: Props) {
  const { reparto: reglas, balance } = proyecto.reglas;
  // Las que no nombran ningún trabajo no eligen a nadie: se ven en Contexto.
  const suyas = reglas.filter((r) => r.tareas.length > 0);
  const [editando, setEditando] = useState<ReglaDeReparto | null>(null);
  const [quitando, setQuitando] = useState<number | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const nueva = () => ({
    id: Math.max(0, ...reglas.map((r) => r.id)) + 1,
    texto: "",
    encendida: true,
    tareas: [],
    usa: [],
    otra_empresa: false,
    origen: "Persona" as const,
  });

  async function guardar(cambio: Partial<Proyecto["reglas"]>) {
    if (ocupado) return false;
    setOcupado(true);
    setError(null);
    let bien = true;
    try {
      alGuardado(await puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, ...cambio }));
    } catch (e) {
      setError(explicar(e));
      bien = false;
    }
    setOcupado(false);
    return bien;
  }

  async function quitar(regla: ReglaDeReparto) {
    if (!(await guardar({ reparto: reglas.filter((r) => r !== regla) }))) return;
    setQuitando(null);
    setEditando((e) => (e?.id === regla.id ? null : e));
  }

  /** Una regla a otro lugar; las demás se recorren. */
  function mover(de: number, a: number) {
    const orden = enOtroLugar(suyas, de, a);
    void guardar({ reparto: reglas.map((r) => (suyas.includes(r) ? orden.shift()! : r)) });
  }

  const apartada = balance.aparte.includes(APARTE);
  const apartar = () => void guardar({ balance: { ...balance, aparte: apartada ? balance.aparte.filter((f) => f !== APARTE) : [...balance.aparte, APARTE] } });
  const quienes = (r: ReglaDeReparto) =>
    [
      !r.encendida && t.apagada,
      r.tareas.map((x) => textos.tareas[x]).join(", "),
      r.usa.map((u) => `${textos.ias[u.ia]}${u.modelo ? ` (${visible(u.modelo)})` : ""}`).join(t.luego),
    ]
      .filter(Boolean)
      .join(". ");

  return (
    <Pantalla
      {...marco}
      className="reparto"
      dato={balance.encendido ? t.eligeMalacate : t.eligenReglas}
      detalle={balance.encendido ? textos.balance.siEncendido : textos.balance.siApagado}
      acciones={
        <>
          <Mas
            grupos={[
              [
                {
                  id: "balance",
                  nombre: balance.encendido ? t.dejarReglas : t.queElija,
                  detalle: balance.encendido ? textos.balance.siApagado : textos.balance.siEncendido,
                  icono: Power,
                  apagada: ocupado,
                  alElegir: () => void guardar({ balance: { ...balance, encendido: !balance.encendido } }),
                },
                { id: "aprendido", nombre: textos.aprendizaje.corto, icono: Sparkles, alElegir: alVerAprendido },
              ],
            ]}
          />
          <Boton onClick={alVolver}>
            <ArrowLeft size={16} aria-hidden="true" /> {textos.equipo.volverAEquipo}
          </Boton>
        </>
      }
    >
      {error && (
        <p className="vidrio denso aviso-suelto" role="alert">
          {error}
        </p>
      )}
      <div className="lado-a-lado crece reparto-arriba">
        {editando ? (
          <Tarjeta vidrio="denso" titulo={editando.texto ? t.cambiar : t.nueva}>
            <Editor
              key={editando.id}
              regla={editando}
              ias={proyecto.reglas.ias}
              motores={motores}
              ocupado={ocupado}
              alCancelar={() => setEditando(null)}
              alGuardar={async (una) => {
                // Encenderla o apagarla mientras se edita no se deshace al guardar.
                const esta = reglas.find((r) => r.id === una.id);
                const reparto = esta ? reglas.map((r) => (r === esta ? { ...una, encendida: esta.encendida } : r)) : [...reglas, una];
                if (await guardar({ reparto })) setEditando(null);
              }}
            />
          </Tarjeta>
        ) : (
          <Balance puente={puente} proyecto={proyecto} nombreModelo={nombreModelo} />
        )}
        <Tarjeta
          titulo={t.reglas}
          aparte={
            <Boton className="boton-icono boton-liso" aria-label={t.nueva} title={t.nueva} onClick={() => setEditando(nueva())}>
              <Plus size={16} aria-hidden="true" />
            </Boton>
          }
          pie={<small>{t.antes}</small>}
        >
          <ol className="lista recorre" aria-label={t.reglas}>
            <Pliega>
              {suyas.map((regla, i) =>
                quitando === regla.id ? (
                  <li key={regla.id}>
                    <div className="pregunta-seguro reparto-seguro" role="group" aria-label={t.seguro}>
                      <strong>{visible(regla.texto)}</strong>
                      <p>{t.seguro}</p>
                      <div>
                        <Boton variante="grana" onClick={() => void quitar(regla)}>
                          {t.si}
                        </Boton>
                        <Boton autoFocus onClick={() => setQuitando(null)}>
                          {t.no}
                        </Boton>
                      </div>
                    </div>
                  </li>
                ) : (
                  <li key={regla.id} data-mueve className={regla.encendida ? undefined : "apagada"}>
                    <Renglon icono={suyas.length > 1 && quitando === null && <Asa i={i} alMover={mover} />} nombre={visible(regla.texto)} detalle={quienes(regla)}>
                      <Mas
                        etiqueta={t.masDe(regla.texto)}
                        grupos={[
                          [
                            { id: "editar", nombre: t.cambiar, icono: Pencil, alElegir: () => setEditando(regla) },
                            {
                              id: "encender",
                              nombre: regla.encendida ? textos.agentes.apagar : textos.agentes.encender,
                              icono: Power,
                              alElegir: () => void guardar({ reparto: reglas.map((r) => (r === regla ? { ...r, encendida: !r.encendida } : r)) }),
                            },
                            i > 0 && { id: "subir", nombre: t.subir, icono: ArrowUp, alElegir: () => mover(i, i - 1) },
                            i < suyas.length - 1 && { id: "bajar", nombre: t.bajar, icono: ArrowDown, alElegir: () => mover(i, i + 1) },
                          ],
                          [{ id: "quitar", nombre: t.quitar, icono: Trash2, alElegir: () => setQuitando(regla.id) }],
                        ]}
                      />
                    </Renglon>
                  </li>
                ),
              )}
            </Pliega>
            {balance.encendido && (
              <li>
                <Renglon nombre={textos.balance.aparte} detalle={textos.balance.aparteDetalle}>
                  <Interruptor etiqueta={textos.balance.aparte} encendido={apartada} alCambiar={apartar} />
                </Renglon>
              </li>
            )}
          </ol>
        </Tarjeta>
      </div>
      <div className="lado-a-lado">{children}</div>
    </Pantalla>
  );
}

type PropsEditor = {
  regla: ReglaDeReparto;
  /** Las del proyecto. */
  ias: Ia[];
  motores: Motor[] | null;
  ocupado: boolean;
  alGuardar: (regla: ReglaDeReparto) => void;
  alCancelar: () => void;
};

function Editor({ regla, ias, motores, ocupado, alGuardar, alCancelar }: PropsEditor) {
  const [una, setUna] = useState(regla);
  const [falta, setFalta] = useState<string | null>(null);
  const cambiar = (cambio: Partial<ReglaDeReparto>) => {
    setUna((u) => ({ ...u, ...cambio }));
    setFalta(null);
  };
  const usa = (i: number, cambio: Partial<Preferencia>) => cambiar({ usa: una.usa.map((u, n) => (n === i ? { ...u, ...cambio } : u)) });

  function subir(i: number) {
    const orden = [...una.usa];
    [orden[i - 1], orden[i]] = [orden[i]!, orden[i - 1]!];
    cambiar({ usa: orden });
  }

  function enviar(e: FormEvent) {
    e.preventDefault();
    if (!una.texto.trim()) return setFalta(t.faltaTexto);
    if (!una.tareas.length) return setFalta(t.faltaTarea);
    if (!una.usa.length) return setFalta(t.faltaIa);
    alGuardar({
      ...una,
      texto: una.texto.trim(),
      usa: una.usa.map((u) => ({ ...u, modelo: u.modelo?.trim() || null })),
      origen: "Persona",
    });
  }

  return (
    <form className="formulario recorre" onSubmit={enviar}>
      <label className="campo">
        <span>{t.texto}</span>
        <input type="text" autoFocus maxLength={200} value={una.texto} onChange={(e) => cambiar({ texto: e.target.value })} />
      </label>
      <fieldset className="campo">
        <legend>{t.cuando}</legend>
        <div className="fichas">
          {TAREAS.map((x) => {
            const puesta = una.tareas.includes(x);
            return (
              <button key={x} type="button" className="ficha" aria-pressed={puesta} onClick={() => cambiar({ tareas: puesta ? una.tareas.filter((y) => y !== x) : [...una.tareas, x] })}>
                {textos.tareas[x]}
              </button>
            );
          })}
        </div>
      </fieldset>
      <fieldset className="campo">
        <legend>{t.usa}</legend>
        {una.usa.map((u, i) => {
          const nombre = textos.ias[u.ia];
          return (
            <div key={u.ia} className={`reparto-ia ia-${u.ia}`}>
              <span>
                <span className="punto" aria-hidden="true" /> {i + 1}. {nombre}
                {!ias.includes(u.ia) && <small> {t.fuera}</small>}
              </span>
              <input className="entrada" type="text" aria-label={t.modelo(nombre)} placeholder={t.cualquierModelo} list={`modelos-${u.ia}`} maxLength={60} value={u.modelo ?? ""} onChange={(e) => usa(i, { modelo: e.target.value })} />
              <datalist id={`modelos-${u.ia}`}>
                {motores?.find((m) => m.ia === u.ia)?.modelos.map((m) => <option key={m.id} value={m.id} label={m.nombre} />)}
              </datalist>
              {i > 0 && (
                <Boton className="boton-icono boton-liso" aria-label={t.subirIa(nombre)} title={t.subirIa(nombre)} onClick={() => subir(i)}>
                  <ArrowUp size={16} aria-hidden="true" />
                </Boton>
              )}
              <Boton className="boton-icono boton-liso" aria-label={t.quitarIa(nombre)} title={t.quitarIa(nombre)} onClick={() => cambiar({ usa: una.usa.filter((_, n) => n !== i) })}>
                <X size={16} aria-hidden="true" />
              </Boton>
            </div>
          );
        })}
        <div className="fichas">
          {ias
            .filter((ia) => !una.usa.some((u) => u.ia === ia))
            .map((ia) => (
              <button key={ia} type="button" className={`ficha ia-${ia}`} aria-label={t.agregarIa(textos.ias[ia])} onClick={() => cambiar({ usa: [...una.usa, { ia, modelo: null, esfuerzo: null }] })}>
                <Plus size={16} aria-hidden="true" /> {textos.ias[ia]}
              </button>
            ))}
        </div>
      </fieldset>
      <Renglon nombre={t.otraEmpresa}>
        <Interruptor etiqueta={t.otraEmpresa} encendido={una.otra_empresa} alCambiar={() => cambiar({ otra_empresa: !una.otra_empresa })} />
      </Renglon>
      {falta && <p role="alert">{falta}</p>}
      <div className="campo-acciones">
        <Boton type="submit" variante="principal" disabled={ocupado}>
          {t.guardar}
        </Boton>
        <Boton onClick={alCancelar}>{t.cancelar}</Boton>
      </div>
    </form>
  );
}
