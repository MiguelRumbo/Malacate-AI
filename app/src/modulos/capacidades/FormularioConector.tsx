import { useState, type FormEvent } from "react";
import type { FichaConector } from "../../contratos";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import "../../ui/Campo.css";

const t = textos.integraciones;
const NUEVA: FichaConector = { nombre: "", para_que: "", programa: "", argumentos: [], variables: [] };

/** El de la comunidad, con su versión fija. Falta poner su complemento en Blender: lo dice la guía. */
const BLENDER: FichaConector = { nombre: "Blender", para_que: t.paraBlender, programa: "uvx", argumentos: ["mcp-for-blender@2.7.0"], variables: [] };

type Props = { inicial?: FichaConector; ocupado: string | null; error: string | null; alGuardar: (ficha: FichaConector) => void; alCancelar: () => void };

/** Vive en internet, o en un puerto de este equipo. */
export const esDireccion = (programa: string) => /^\s*https?:/i.test(programa);

const lineas = (texto: string) => texto.split("\n").filter((l) => l.trim() !== "");

export function FormularioConector({ inicial = NUEVA, ocupado, error, alGuardar, alCancelar }: Props) {
  const [nombre, setNombre] = useState(inicial.nombre);
  const [paraQue, setParaQue] = useState(inicial.para_que);
  const [programa, setPrograma] = useState(inicial.programa);
  const [argumentos, setArgumentos] = useState(inicial.argumentos.join("\n"));
  const [variables, setVariables] = useState(inicial.variables.join("\n"));
  const web = esDireccion(programa);
  const listo = nombre.trim() !== "" && programa.trim() !== "";

  function llenar(ficha: FichaConector) {
    setNombre(ficha.nombre);
    setParaQue(ficha.para_que);
    setPrograma(ficha.programa);
    setArgumentos(ficha.argumentos.join("\n"));
  }

  function enviar(e: FormEvent) {
    e.preventDefault();
    if (listo && !ocupado) alGuardar({ nombre, para_que: paraQue, programa, argumentos: web ? [] : lineas(argumentos), variables: lineas(variables).map((v) => v.trim()) });
  }

  return (
    <form className="formulario" onSubmit={enviar}>
      {inicial === NUEVA && (
        <div className="campo-acciones">
          <Boton onClick={() => llenar(BLENDER)}>{t.deBlender}</Boton>
        </div>
      )}
      <label className="campo">
        <span>{t.nombre}</span>
        <input type="text" autoFocus maxLength={40} placeholder={t.ejemploNombre} value={nombre} onChange={(e) => setNombre(e.target.value)} />
      </label>
      <label className="campo">
        <span>{t.paraQue}</span>
        <input type="text" maxLength={120} placeholder={t.ejemploParaQue} value={paraQue} onChange={(e) => setParaQue(e.target.value)} />
      </label>
      <label className="campo">
        <span>{t.programa}</span>
        <input type="text" spellCheck={false} placeholder={t.ejemploPrograma} value={programa} onChange={(e) => setPrograma(e.target.value)} />
        <small>{t.programaDetalle}</small>
      </label>
      {!web && (
        <label className="campo">
          <span>{t.argumentos}</span>
          <textarea rows={3} spellCheck={false} placeholder={t.ejemploArgumentos} value={argumentos} onChange={(e) => setArgumentos(e.target.value)} />
        </label>
      )}
      <label className="campo">
        <span>{web ? t.variable : t.variables}</span>
        <textarea rows={web ? 1 : 2} spellCheck={false} placeholder={t.ejemploVariables} value={variables} onChange={(e) => setVariables(e.target.value)} />
        <small>{t.variablesDetalle}</small>
      </label>
      {error && <p role="alert">{error}</p>}
      <div className="campo-acciones">
        <Boton type="submit" variante="principal" disabled={!listo}>
          {t.guardar}
        </Boton>
        <Boton onClick={alCancelar}>{t.cancelar}</Boton>
      </div>
      <small>{t.naceApagado}</small>
    </form>
  );
}
