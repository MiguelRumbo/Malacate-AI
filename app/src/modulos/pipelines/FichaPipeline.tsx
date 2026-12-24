import { useState, type FormEvent } from "react";
import type { Ia, PasoDePipeline, Receta, Tarea } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";
import { nombrePaso } from "./palabras";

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

export function FichaPipeline({ inicial = NUEVA, ias, ocupado, error, alGuardar, alCancelar }: Props) {
  const [receta, setReceta] = useState(inicial);
  // Cada paso lleva su clave: al moverlo, lo escrito y el foco van con él.
  const [claves, setClaves] = useState(() => inicial.pasos.map((_, i) => i));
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

  function enviar(e: FormEvent) {
    e.preventDefault();
    if (listo) alGuardar(receta);
  }

  return (
    <form className="formulario pipeline-ficha" onSubmit={enviar}>
      <label className="campo">
        <span>{t.nombre}</span>
        <input type="text" autoFocus maxLength={60} value={receta.nombre} onChange={(e) => setReceta({ ...receta, nombre: e.target.value })} />
      </label>
      <label className="campo">
        <span>{t.detalle}</span>
        <input type="text" maxLength={200} value={receta.detalle} onChange={(e) => setReceta({ ...receta, detalle: e.target.value })} />
      </label>
      <ol>
        {pasos.map((p, i) => (
          <li key={claves[i]}>
            <header>
              <strong>{t.paso(i + 1, p.tipo === "Ia" ? t.unaIa : nombrePaso(p))}</strong>
              <Boton aria-label={t.subir(i + 1)} aria-disabled={i === 0} onClick={() => i > 0 && poner(subir(pasos, i), subir(claves, i))}>
                ↑
              </Boton>
              <Boton aria-label={t.quitarPaso(i + 1)} onClick={() => poner(quitar(pasos, i), quitar(claves, i))}>
                ✕
              </Boton>
            </header>
            {p.tipo === "Ia" && (
              <>
                <label className="campo">
                  <span>{t.titulo}</span>
                  <input type="text" maxLength={60} value={p.dato.titulo} onChange={(e) => cambiar(i, { ...p, dato: { ...p.dato, titulo: e.target.value } })} />
                </label>
                <label className="campo">
                  <span>{t.instrucciones}</span>
                  <textarea rows={3} maxLength={4000} value={p.dato.instrucciones} onChange={(e) => cambiar(i, { ...p, dato: { ...p.dato, instrucciones: e.target.value } })} />
                </label>
                <div className="equipo-botones">
                  <Menu etiqueta={textos.agentes.tarea} valor={p.dato.tarea} opciones={TAREAS.map((id) => ({ id, nombre: textos.tareas[id] }))} alElegir={(id) => cambiar(i, { ...p, dato: { ...p.dato, tarea: id as Tarea } })} />
                  <Menu
                    etiqueta={textos.agentes.quien}
                    valor={p.dato.ia ?? ""}
                    opciones={[{ id: "", nombre: textos.agentes.cualquiera, detalle: textos.agentes.cualquieraDetalle }, ...ias.map((ia) => ({ id: ia, nombre: textos.ias[ia], ia }))]}
                    alElegir={(id) => cambiar(i, { ...p, dato: { ...p.dato, ia: (id || null) as Ia | null } })}
                  />
                  {p.dato.tarea !== "Revisar" && (
                    <label className="opcion">
                      <input type="checkbox" checked={p.dato.solo_lectura} onChange={(e) => cambiar(i, { ...p, dato: { ...p.dato, solo_lectura: e.target.checked } })} />
                      {t.soloLectura}
                    </label>
                  )}
                </div>
                {p.dato.tarea === "Revisar" && <small>{t.revisaDetalle}</small>}
              </>
            )}
            {p.tipo === "Comprobar" && (
              <label className="campo">
                <span>{t.orden}</span>
                <input type="text" className="mono" maxLength={500} placeholder={t.ejemploOrden} value={p.dato.orden} onChange={(e) => cambiar(i, { ...p, dato: { orden: e.target.value } })} />
                <small>{t.ordenDetalle}</small>
              </label>
            )}
            {p.tipo === "Aprobar" && <small>{t.aprobarDetalle}</small>}
            {p.tipo === "Publicar" && <small>{t.publicarDetalle}</small>}
          </li>
        ))}
      </ol>
      {pasos.length < MAXIMO && (
        <div className="equipo-botones" role="group" aria-label={t.agregar}>
          {CLASES.map((clase) => (
            <Boton key={clase} onClick={() => poner([...pasos, vacio(clase)], [...claves, Math.max(-1, ...claves) + 1])}>
              + {t.clases[clase]}
            </Boton>
          ))}
        </div>
      )}
      {error && <p role="alert">{error}</p>}
      <div className="equipo-botones">
        <Boton type="submit" variante="principal" disabled={!listo}>
          {t.guardar}
        </Boton>
        <Boton onClick={alCancelar}>{t.cancelar}</Boton>
      </div>
    </form>
  );
}
