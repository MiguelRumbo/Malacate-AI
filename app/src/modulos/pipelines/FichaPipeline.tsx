import { ArrowUp, Check, Plus, Trash2 } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { Ia, PasoDePipeline, Receta, Tarea } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Menu } from "../../ui/Menu";
import { Asa } from "../../ui/Asa";
import { enOtroLugar } from "../../ui/levantar";
import { Pliega } from "../../ui/Pliega";
import { Pantalla } from "../../ui/Pantalla";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { ICONO_DE_PASO, iconoDe, nombrePaso } from "./palabras";
import { quien } from "./Pasos";

const t = textos.pipelines;
const TAREAS = Object.keys(textos.tareas) as Tarea[];
const CLASES = ["Ia", "Aprobar", "Comprobar", "Publicar"] as const;
const MAXIMO = 12;
const NUEVA: Receta = { nombre: "", detalle: "", pasos: [{ tipo: "Ia", dato: { titulo: "", instrucciones: "", tarea: "Implementar", solo_lectura: false, ia: null } }] };

const vacio = (clase: (typeof CLASES)[number]): PasoDePipeline => {
  if (clase === "Ia") return structuredClone(NUEVA.pasos[0]!);
  return clase === "Comprobar" ? { tipo: clase, dato: { orden: "" } } : { tipo: clase };
};

type Props = {
  inicial?: Receta;
  ias: Ia[];
  ocupado: boolean;
  error: string | null;
  alGuardar: (receta: Receta) => void;
  alCancelar: () => void;
};

/** Los pasos a la izquierda; el que se está cambiando, a la derecha. */
export function FichaPipeline({ inicial = NUEVA, ias, ocupado, error, alGuardar, alCancelar }: Props) {
  const [receta, setReceta] = useState(inicial);
  // Cada paso lleva su clave: al moverlo, lo escrito y el foco van con él.
  const [claves, setClaves] = useState(() => inicial.pasos.map((_, i) => i));
  const [elegido, setElegido] = useState(0);
  const { pasos } = receta;
  const lleno = (p: PasoDePipeline) => (p.tipo === "Ia" ? p.dato.titulo.trim() !== "" && p.dato.instrucciones.trim() !== "" : p.tipo !== "Comprobar" || p.dato.orden.trim() !== "");
  const listo = receta.nombre.trim() !== "" && pasos.length > 0 && pasos.every(lleno) && !ocupado;

  const poner = (nuevos: PasoDePipeline[], orden = claves) => {
    setReceta((r) => ({ ...r, pasos: nuevos }));
    setClaves(orden);
  };
  const cambiar = (i: number, paso: PasoDePipeline) => poner(pasos.map((p, n) => (n === i ? paso : p)));
  const quitar = <T,>(lista: T[], i: number) => lista.filter((_, n) => n !== i);
  const subir = <T,>(lista: T[], i: number) => lista.map((x, n) => (n === i - 1 ? lista[i]! : n === i ? lista[i - 1]! : x));

  const mover = (de: number, a: number) => {
    poner(enOtroLugar(pasos, de, a), enOtroLugar(claves, de, a));
    setElegido(a);
  };

  function enviar(e: FormEvent) {
    e.preventDefault();
    if (listo) alGuardar(receta);
  }

  const cual = Math.min(elegido, pasos.length - 1);
  const p = pasos[cual];
  const agregar = (clase: string) => {
    setElegido(pasos.length);
    poner([...pasos, vacio(clase as (typeof CLASES)[number])], [...claves, Math.max(-1, ...claves) + 1]);
  };
  return (
    <form className="pipeline-ficha" onSubmit={enviar}>
      <Pantalla
        sobre={t.uno}
        dato={receta.nombre.trim() || t.nuevo}
        detalle={receta.detalle || t.paraQue}
        acciones={
          <>
            <Boton onClick={alCancelar}>{t.cancelar}</Boton>
            <Boton type="submit" variante="principal" disabled={!listo}>
              <Check size={16} aria-hidden="true" /> {t.guardar}
            </Boton>
          </>
        }
      >
        {error && (
          <p className="vidrio denso pipelines-aviso" role="alert">
            {error}
          </p>
        )}
        <div className="lado-a-lado pipelines">
          <Tarjeta
            pie={
              pasos.length < MAXIMO && (
                <Menu etiqueta={t.agregar} rotulo={t.agregar} icono={<Plus size={16} aria-hidden="true" />} haciaArriba valor="" opciones={CLASES.map((id) => ({ id, nombre: t.clases[id], detalle: t.clasesDetalle[id] }))} alElegir={agregar} />
              )
            }
          >
            <label className="campo">
              <span>{t.nombre}</span>
              <input type="text" autoFocus maxLength={60} value={receta.nombre} onChange={(e) => setReceta({ ...receta, nombre: e.target.value })} />
            </label>
            <label className="campo">
              <span>{t.detalle}</span>
              <input type="text" maxLength={200} value={receta.detalle} onChange={(e) => setReceta({ ...receta, detalle: e.target.value })} />
            </label>
            <ol className="elegibles" aria-label={t.losPasos}>
              <Pliega>
                {pasos.map((paso, i) => {
                  const Icono = ICONO_DE_PASO[iconoDe(paso)];
                  const nombre = visible(nombrePaso(paso)) || t.sinNombre;
                  return (
                    <li key={claves[i]} data-mueve>
                      {pasos.length > 1 && <Asa i={i} alMover={mover} />}
                      <button type="button" aria-current={i === cual ? "true" : undefined} onClick={() => setElegido(i)}>
                        <Icono size={16} aria-hidden="true" />
                        <span className="renglon-texto">
                          <span>{t.paso(i + 1, nombre)}</span>
                          <small>{quien(paso) || t.faltaComando}</small>
                        </span>
                      </button>
                      {i > 0 && (
                        <Boton
                          className="boton-icono boton-liso"
                          aria-label={t.subir(i + 1)}
                          title={t.subir(i + 1)}
                          onClick={() => {
                            poner(subir(pasos, i), subir(claves, i));
                            setElegido(i - 1);
                          }}
                        >
                          <ArrowUp size={16} aria-hidden="true" />
                        </Boton>
                      )}
                    </li>
                  );
                })}
              </Pliega>
            </ol>
          </Tarjeta>
          {p && (
            <Tarjeta
              key={claves[cual]}
              vidrio="denso"
              titulo={visible(nombrePaso(p)) || t.sinNombre}
              pie={
                pasos.length > 1 && (
                  <Boton onClick={() => poner(quitar(pasos, cual), quitar(claves, cual))}>
                    <Trash2 size={16} aria-hidden="true" /> {t.quitarPaso}
                  </Boton>
                )
              }
            >
              {p.tipo === "Ia" && (
                <>
                  <label className="campo">
                    <span>{t.titulo}</span>
                    <input type="text" maxLength={60} value={p.dato.titulo} onChange={(e) => cambiar(cual, { ...p, dato: { ...p.dato, titulo: e.target.value } })} />
                  </label>
                  <label className="campo">
                    <span>{t.instrucciones}</span>
                    <textarea rows={4} maxLength={4000} value={p.dato.instrucciones} onChange={(e) => cambiar(cual, { ...p, dato: { ...p.dato, instrucciones: e.target.value } })} />
                  </label>
                  <div className="lista">
                    <Renglon nombre={textos.agentes.tarea} detalle={p.dato.tarea === "Revisar" ? t.revisaDetalle : undefined}>
                      <Menu etiqueta={textos.agentes.tarea} valor={p.dato.tarea} opciones={TAREAS.map((id) => ({ id, nombre: textos.tareas[id] }))} alElegir={(id) => cambiar(cual, { ...p, dato: { ...p.dato, tarea: id as Tarea } })} />
                    </Renglon>
                    <Renglon nombre={textos.agentes.quien}>
                      <Menu
                        etiqueta={textos.agentes.quien}
                        valor={p.dato.ia ?? ""}
                        opciones={[{ id: "", nombre: textos.agentes.cualquiera, detalle: textos.agentes.cualquieraDetalle }, ...ias.map((ia) => ({ id: ia, nombre: textos.ias[ia], ia }))]}
                        alElegir={(id) => cambiar(cual, { ...p, dato: { ...p.dato, ia: (id || null) as Ia | null } })}
                      />
                    </Renglon>
                    {p.dato.tarea !== "Revisar" && (
                      <Renglon nombre={t.soloLectura}>
                        <Interruptor etiqueta={t.soloLectura} encendido={p.dato.solo_lectura} alCambiar={() => cambiar(cual, { ...p, dato: { ...p.dato, solo_lectura: !p.dato.solo_lectura } })} />
                      </Renglon>
                    )}
                  </div>
                </>
              )}
              {p.tipo === "Comprobar" && (
                <label className="campo">
                  <span>{t.orden}</span>
                  <input type="text" className="mono" maxLength={500} placeholder={t.ejemploOrden} value={p.dato.orden} onChange={(e) => cambiar(cual, { ...p, dato: { orden: e.target.value } })} />
                  <small>{t.ordenDetalle}</small>
                </label>
              )}
              {p.tipo === "Aprobar" && <p>{t.aprobarDetalle}</p>}
              {p.tipo === "Publicar" && <p>{t.publicarDetalle}</p>}
            </Tarjeta>
          )}
        </div>
      </Pantalla>
    </form>
  );
}
