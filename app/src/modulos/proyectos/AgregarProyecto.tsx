import { useState, type FormEvent } from "react";
import type { Ia, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import "./proyectos.css";

const t = textos.proyectos;

export function SinProyectos({ alAgregar }: { alAgregar: () => void }) {
  return (
    <div className="proyectos-centro">
      <h1>{t.vacio.titulo}</h1>
      <p>{t.vacio.detalle}</p>
      <Boton variante="principal" onClick={alAgregar}>
        {t.agregar}
      </Boton>
    </div>
  );
}

type Props = {
  puente: Puente;
  /** Solo las que se pueden usar; `null` mientras se revisan. */
  ias: Ia[] | null;
  alRevisar: () => void;
  alVerGuia: () => void;
  alAgregado: (proyecto: Proyecto) => void;
  alCancelar: () => void;
};

export function AgregarProyecto({ puente, ias, alRevisar, alVerGuia, alAgregado, alCancelar }: Props) {
  const [carpeta, setCarpeta] = useState<string | null>(null);
  const [nombre, setNombre] = useState("");
  const [elegida, setElegida] = useState<Ia | null>(null);
  const [confia, setConfia] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const ia = elegida && ias?.includes(elegida) ? elegida : (ias?.[0] ?? null);
  const listo = carpeta !== null && nombre.trim() !== "" && ia !== null && confia && !ocupado;

  async function elegir() {
    setError(null);
    try {
      const nueva = await puente.elegirCarpeta();
      if (nueva === null) return;
      setCarpeta(nueva);
      setNombre(nueva.split(/[\\/]/).filter(Boolean).at(-1) ?? "");
      // La confianza es sobre una carpeta concreta: con otra se vuelve a preguntar.
      setConfia(false);
    } catch (e) {
      setError(explicar(e));
    }
  }

  async function registrar(e: FormEvent) {
    e.preventDefault();
    if (!listo) return;
    setOcupado(true);
    setError(null);
    try {
      alAgregado(await puente.registrarProyecto(nombre.trim(), ia));
    } catch (fallo) {
      setError(explicar(fallo));
      setOcupado(false);
    }
  }

  return (
    <form className="proyectos-nuevo" aria-labelledby="proyectos-titulo" onSubmit={(e) => void registrar(e)}>
      <h1 id="proyectos-titulo">{t.agregar}</h1>

      <div className="campo">
        <span>{t.carpeta}</span>
        {carpeta && <code>{carpeta}</code>}
        <Boton variante={carpeta ? "secundario" : "principal"} onClick={() => void elegir()}>
          {carpeta ? t.otraCarpeta : t.elegirCarpeta}
        </Boton>
      </div>

      <label className="campo">
        <span>{t.nombre}</span>
        <input type="text" value={nombre} onChange={(e) => setNombre(e.target.value)} />
      </label>

      <fieldset className="campo">
        <legend>{t.ia}</legend>
        {!ias && <p>{textos.motores.revisando}</p>}
        {ias?.map((opcion) => (
          <label key={opcion} className={`opcion ia-${opcion}`}>
            <input type="radio" name="ia" checked={opcion === ia} onChange={() => setElegida(opcion)} />
            <span className="punto" aria-hidden="true" />
            {textos.ias[opcion]}
          </label>
        ))}
        {ias && !ia && (
          <>
            <p>{t.sinIa}</p>
            <Boton onClick={alVerGuia}>{textos.guiaCli.abrir}</Boton>
            <Boton onClick={alRevisar}>{t.revisar}</Boton>
          </>
        )}
      </fieldset>

      <fieldset className="campo confianza">
        <legend>{t.confianzaTitulo}</legend>
        <label className="opcion">
          <input type="checkbox" checked={confia} disabled={!carpeta} onChange={(e) => setConfia(e.target.checked)} />
          {t.confianza}
        </label>
      </fieldset>

      {error && <p role="alert">{error}</p>}
      <div className="campo-acciones">
        <Boton type="submit" variante={carpeta ? "principal" : "secundario"} disabled={!listo}>
          {t.agregar}
        </Boton>
        <Boton onClick={alCancelar}>{t.cancelar}</Boton>
      </div>
    </form>
  );
}
