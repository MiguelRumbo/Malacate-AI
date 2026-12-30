import { useState, type FormEvent } from "react";
import type { Eleccion, Ia, Preferencia, Proyecto, ReglaDeReparto, Tarea } from "../../contratos";
import type { Motor, Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { esHoy, hora } from "../../ui/hora";
import { Interruptor } from "../../ui/Interruptor";
import { Menu } from "../../ui/Menu";
import { Preparar } from "./Preparar";
import { AbrirHilos } from "./AbrirHilos";
import "./reparto.css";

const t = textos.quien;
const TAREAS = Object.keys(textos.tareas) as Tarea[];

type Props = {
  puente: Puente;
  proyecto: Proyecto;
  motores: Motor[] | null;
  nombreModelo: (ia: Ia, id: string | null) => string | null;
  alGuardado: (proyecto: Proyecto) => void;
};

/** Se usa con `key` del proyecto. */
export function Reparto({ puente, proyecto, motores, nombreModelo, alGuardado }: Props) {
  const reglas = proyecto.reglas.reparto;
  const [editando, setEditando] = useState<ReglaDeReparto | null>(null);
  const [quitando, setQuitando] = useState<number | null>(null);
  const [arrastrada, setArrastrada] = useState<number | null>(null);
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

  async function guardar(reparto: ReglaDeReparto[]) {
    if (ocupado) return false;
    setOcupado(true);
    setError(null);
    let bien = true;
    try {
      alGuardado(await puente.cambiarReglas(proyecto.id, { ...proyecto.reglas, reparto }));
    } catch (e) {
      setError(explicar(e));
      bien = false;
    }
    setOcupado(false);
    return bien;
  }

  async function quitar(regla: ReglaDeReparto) {
    if (!(await guardar(reglas.filter((r) => r !== regla)))) return;
    setQuitando(null);
    setEditando((e) => (e?.id === regla.id ? null : e));
  }

  /** Cambia de lugar dos reglas; las demás no se mueven. */
  function cambiar(a: ReglaDeReparto, b: ReglaDeReparto | undefined) {
    if (b && a !== b) void guardar(reglas.map((r) => (r === a ? b : r === b ? a : r)));
  }

  /** Arrastrar pone una antes o después de otra. */
  function soltar(sobre: ReglaDeReparto) {
    const movida = reglas.find((r) => r.id === arrastrada);
    setArrastrada(null);
    if (!movida || movida === sobre) return;
    const resto = reglas.filter((r) => r !== movida);
    resto.splice(reglas.indexOf(sobre), 0, movida);
    void guardar(resto);
  }

  function lista(titulo: string, detalle: string | null, suyas: ReglaDeReparto[]) {
    return (
      <section aria-label={titulo}>
        <h2>{titulo}</h2>
        {detalle && <p>{detalle}</p>}
        {!suyas.length && <p>{t.sinReglas}</p>}
        <ol>
          {suyas.map((regla, i) => (
            <li
              key={regla.id}
              draggable
              onDragStart={(e) => {
                e.dataTransfer.setData("text/plain", String(regla.id));
                setArrastrada(regla.id);
              }}
              onDragEnd={() => setArrastrada(null)}
              onDragOver={(e) => arrastrada !== null && e.preventDefault()}
              onDrop={(e) => {
                e.preventDefault();
                soltar(regla);
              }}
            >
              <div className="regla">
                <div className={regla.encendida ? "regla-texto" : "regla-texto apagada"}>
                  <span>{visible(regla.texto)}</span>
                  <small>
                    {[
                      !regla.encendida && <span key="a">{t.apagada}</span>,
                      ...regla.tareas.map((x) => <span key={x}>{textos.tareas[x]}</span>),
                      ...regla.usa.map((u, n) => <span key={`u${n}`}>{`${n + 1}. ${textos.ias[u.ia]}${u.modelo ? ` (${visible(u.modelo)})` : ""}`}</span>),
                    ]}
                  </small>
                </div>
                <div className="equipo-botones">
                  <Boton aria-label={t.subir(regla.texto)} aria-disabled={ocupado || i === 0} onClick={() => cambiar(regla, suyas[i - 1])}>
                    ↑
                  </Boton>
                  <Boton aria-label={t.bajar(regla.texto)} aria-disabled={ocupado || i === suyas.length - 1} onClick={() => cambiar(regla, suyas[i + 1])}>
                    ↓
                  </Boton>
                  <Boton aria-label={t.editar(regla.texto)} onClick={() => setEditando(regla)}>
                    ✎
                  </Boton>
                  <Boton aria-label={t.quitar(regla.texto)} onClick={() => setQuitando(regla.id)}>
                    ✕
                  </Boton>
                  <Interruptor
                    etiqueta={t.encender(regla.texto)}
                    encendido={regla.encendida}
                    alCambiar={() => void guardar(reglas.map((r) => (r === regla ? { ...r, encendida: !r.encendida } : r)))}
                  />
                </div>
              </div>
              {quitando === regla.id && (
                <div className="equipo-botones" role="group" aria-label={t.seguro}>
                  <span>{t.seguro}</span>
                  <Boton autoFocus onClick={() => setQuitando(null)}>
                    {t.no}
                  </Boton>
                  <Boton onClick={() => void quitar(regla)}>{t.si}</Boton>
                </div>
              )}
            </li>
          ))}
        </ol>
      </section>
    );
  }

  return (
    <div className="equipo">
      <h1>{t.titulo}</h1>
      <p>{t.detalle}</p>
      <div className="equipo-botones">
        <Boton onClick={() => setEditando(nueva())}>{t.nueva}</Boton>
      </div>
      {error && <p role="alert">{error}</p>}
      {editando && (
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
            const nuevas = esta ? reglas.map((r) => (r === esta ? { ...una, encendida: esta.encendida } : r)) : [...reglas, una];
            if (await guardar(nuevas)) setEditando(null);
          }}
        />
      )}
      {lista(t.reglas, null, reglas.filter((r) => r.tareas.length > 0))}
      {lista(t.consejos, t.consejosDetalle, reglas.filter((r) => r.tareas.length === 0))}
      <AbrirHilos puente={puente} proyecto={proyecto} alGuardado={alGuardado} />
      <Preparar puente={puente} proyecto={proyecto} alGuardado={alGuardado} />
      <Ensayo puente={puente} proyecto={proyecto} nombreModelo={nombreModelo} />
    </div>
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
    if (una.tareas.length && !una.usa.length) return setFalta(t.faltaIa);
    alGuardar({
      ...una,
      texto: una.texto.trim(),
      usa: una.usa.map((u) => ({ ...u, modelo: u.modelo?.trim() || null })),
      origen: "Persona",
    });
  }

  return (
    <form className="editor formulario" onSubmit={enviar}>
      <label className="campo">
        <span>{t.texto}</span>
        <textarea autoFocus rows={2} maxLength={200} value={una.texto} onChange={(e) => cambiar({ texto: e.target.value })} />
      </label>
      <fieldset>
        <legend>{t.cuando}</legend>
        {TAREAS.map((x) => (
          <label key={x}>
            <input
              type="checkbox"
              checked={una.tareas.includes(x)}
              onChange={(e) => cambiar({ tareas: e.target.checked ? [...una.tareas, x] : una.tareas.filter((y) => y !== x) })}
            />
            {textos.tareas[x]}
          </label>
        ))}
        {!una.tareas.length && <small>{t.sinTareas}</small>}
      </fieldset>
      <fieldset>
        <legend>{t.usa}</legend>
        {una.usa.map((u, i) => {
          const nombre = textos.ias[u.ia];
          return (
            <div key={u.ia} className={`editor-ia ia-${u.ia}`}>
              <span>
                <span className="punto" aria-hidden="true" /> {i + 1}. {nombre}
                {!ias.includes(u.ia) && <small> {t.fuera}</small>}
              </span>
              <input type="text" aria-label={t.modelo(nombre)} placeholder={t.cualquierModelo} list={`modelos-${u.ia}`} maxLength={60} value={u.modelo ?? ""} onChange={(e) => usa(i, { modelo: e.target.value })} />
              <datalist id={`modelos-${u.ia}`}>
                {motores?.find((m) => m.ia === u.ia)?.modelos.map((m) => <option key={m.id} value={m.id} label={m.nombre} />)}
              </datalist>
              {i > 0 && (
                <Boton aria-label={t.subirIa(nombre)} onClick={() => subir(i)}>
                  ↑
                </Boton>
              )}
              <Boton aria-label={t.quitarIa(nombre)} onClick={() => cambiar({ usa: una.usa.filter((_, n) => n !== i) })}>
                ✕
              </Boton>
            </div>
          );
        })}
        <div className="equipo-botones">
          {ias
            .filter((ia) => !una.usa.some((u) => u.ia === ia))
            .map((ia) => (
              <Boton key={ia} onClick={() => cambiar({ usa: [...una.usa, { ia, modelo: null, esfuerzo: null }] })}>
                {t.agregarIa(textos.ias[ia])}
              </Boton>
            ))}
        </div>
      </fieldset>
      <label>
        <input type="checkbox" checked={una.otra_empresa} onChange={(e) => cambiar({ otra_empresa: e.target.checked })} />
        {t.otraEmpresa}
      </label>
      {falta && <p role="alert">{falta}</p>}
      <div className="equipo-botones">
        <Boton type="submit" variante="principal" disabled={ocupado}>
          {t.guardar}
        </Boton>
        <Boton onClick={alCancelar}>{t.cancelar}</Boton>
      </div>
    </form>
  );
}

function Ensayo({ puente, proyecto, nombreModelo }: Pick<Props, "puente" | "proyecto" | "nombreModelo">) {
  const [tarea, setTarea] = useState<Tarea>("Implementar");
  const [error, setError] = useState<string | null>(null);
  // Vale solo para las reglas con que se probó.
  const [dicho, setDicho] = useState<{ reglas: Proyecto["reglas"]; eleccion: Eleccion } | null>(null);
  const eleccion = dicho?.reglas === proyecto.reglas ? dicho.eleccion : null;

  async function ensayar() {
    setError(null);
    setDicho(null);
    try {
      setDicho({ reglas: proyecto.reglas, eleccion: await puente.ensayarReparto(proyecto.id, tarea) });
    } catch (e) {
      setError(explicar(e));
    }
  }

  return (
    <section aria-label={t.probar}>
      <h2>{t.probar}</h2>
      <div className="equipo-botones">
        <Menu
          etiqueta={t.tarea}
          haciaArriba
          valor={tarea}
          opciones={TAREAS.map((id) => ({ id, nombre: textos.tareas[id] }))}
          alElegir={(id) => {
            setTarea(id as Tarea);
            setDicho(null);
          }}
        />
        <Boton onClick={() => void ensayar()}>{t.ensayar}</Boton>
      </div>
      <div className="ensayo" role="status" aria-label={t.probar}>
        {eleccion && <Respuesta eleccion={eleccion} nombreModelo={nombreModelo} />}
      </div>
      {error && <p role="alert">{error}</p>}
    </section>
  );
}

const cuando = (segundos: number) => (esHoy(segundos) ? textos.nudo.hoy : textos.nudo.otroDia)(hora(segundos)).toLowerCase();

function Respuesta({ eleccion: e, nombreModelo }: { eleccion: Eleccion; nombreModelo: Props["nombreModelo"] }) {
  if (e.tipo === "Trabaja") {
    const { ia, modelo, regla } = e.dato;
    return (
      <>
        <strong>{t.hace(textos.ias[ia], nombreModelo(ia, modelo))}</strong>
        <p>{regla ? t.porRegla(visible(regla)) : t.sinRegla}</p>
      </>
    );
  }
  if (e.tipo === "Espera") return <p>{t.espera(textos.ias[e.dato.ia], cuando(e.dato.hasta))}</p>;
  if (e.tipo === "SinCuota") return <p>{e.dato.reinicio === null ? t.sinCuota : t.sinCuotaHasta(cuando(e.dato.reinicio))}</p>;
  return <p>{e.tipo === "Pregunta" ? t.pregunta : e.tipo === "SinModo" ? t.sinModo : t.sinPermitidas}</p>;
}
