import { useState, type FormEvent } from "react";
import type { Ficha, Figura, Ia, Modo, Tarea } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { figuras } from "../../ui/figuras";
import { FiguraAgente } from "../../ui/FiguraAgente";
import { Menu } from "../../ui/Menu";
import { Renglon } from "../../ui/Tarjeta";

const t = textos.agentes;
const FIGURAS = Object.keys(figuras) as Figura[];
const TAREAS = Object.keys(textos.tareas) as Tarea[];
const MODOS = Object.keys(textos.modos) as Modo[];
const NUEVA: Ficha = { nombre: "", figura: "cuadrado", instrucciones: "", tarea: "Implementar", modo: "Auto", ia: null };

type Props = {
  inicial?: Ficha;
  ias: Ia[];
  ocupado: boolean;
  error: string | null;
  alGuardar: (ficha: Ficha) => void;
  alCancelar: () => void;
};

export function FichaAgente({ inicial = NUEVA, ias, ocupado, error, alGuardar, alCancelar }: Props) {
  const [ficha, setFicha] = useState(inicial);
  const cambiar = (cambio: Partial<Ficha>) => setFicha((f) => ({ ...f, ...cambio }));
  const listo = ficha.nombre.trim() !== "" && ficha.instrucciones.trim() !== "" && !ocupado;

  function enviar(e: FormEvent) {
    e.preventDefault();
    if (listo) alGuardar(ficha);
  }

  return (
    <form className="formulario" onSubmit={enviar}>
      <label className="campo">
        <span>{t.nombre}</span>
        <input type="text" autoFocus maxLength={40} placeholder={t.ejemploNombre} value={ficha.nombre} onChange={(e) => cambiar({ nombre: e.target.value })} />
      </label>
      <fieldset className="agente-figuras">
        <legend>{t.figura}</legend>
        {FIGURAS.map((figura) => (
          <label key={figura} title={t.figuras[figura]}>
            <input type="radio" name="figura" aria-label={t.figuras[figura]} checked={ficha.figura === figura} onChange={() => cambiar({ figura })} />
            <FiguraAgente figura={figura} lado={32} />
          </label>
        ))}
      </fieldset>
      <label className="campo">
        <span>{t.instrucciones}</span>
        <textarea rows={7} maxLength={16000} placeholder={t.ejemploInstrucciones} value={ficha.instrucciones} onChange={(e) => cambiar({ instrucciones: e.target.value })} />
      </label>
      <div className="lista">
        <Renglon nombre={t.tarea}>
          <Menu etiqueta={t.tarea} valor={ficha.tarea} opciones={TAREAS.map((id) => ({ id, nombre: textos.tareas[id] }))} alElegir={(id) => cambiar({ tarea: id as Tarea })} />
        </Renglon>
        <Renglon nombre={t.queIa}>
          <Menu
            etiqueta={t.queIa}
            valor={ficha.ia ?? ""}
            opciones={[{ id: "", nombre: t.cualquiera, detalle: t.cualquieraDetalle }, ...ias.map((ia) => ({ id: ia, nombre: textos.ias[ia], ia }))]}
            alElegir={(id) => cambiar({ ia: (id || null) as Ia | null })}
          />
        </Renglon>
        <Renglon nombre={t.hasta} detalle={t.nuncaMas}>
          <Menu etiqueta={t.hasta} haciaArriba valor={ficha.modo} opciones={MODOS.map((id) => ({ id, ...textos.modos[id] }))} alElegir={(id) => cambiar({ modo: id as Modo })} />
        </Renglon>
      </div>
      {error && <p role="alert">{error}</p>}
      <div className="campo-acciones">
        <Boton type="submit" variante="principal" disabled={!listo}>
          {t.guardar}
        </Boton>
        <Boton onClick={alCancelar}>{t.cancelar}</Boton>
      </div>
    </form>
  );
}
