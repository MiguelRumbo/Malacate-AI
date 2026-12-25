import { useState, type FormEvent } from "react";
import type { Conexion } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Prestar } from "../../ui/Prestar";
import "../../ui/Campo.css";
import { Consultar } from "./Consultar";
import { explicarBases } from "./explicar";
import { claseDe, deEsteEquipo } from "./palabras";

const t = textos.bases;

type Props = { puente: Puente; conexion: Conexion; alCambiar: () => Promise<void>; alEditar: () => void };

function lugar({ donde }: Conexion["ficha"]): string {
  if (donde.tipo === "Servidor") return `${donde.dato.usuario}@${donde.dato.servidor}:${donde.dato.puerto}${donde.dato.base && ` / ${donde.dato.base}`}`;
  if (donde.tipo === "Archivo") return donde.dato.ruta;
  return donde.dato.local || [donde.dato.perfil || t.perfilVacio, donde.dato.region].filter(Boolean).join(" · ");
}

export function VerConexion({ puente, conexion: c, alCambiar, alEditar }: Props) {
  const [clave, setClave] = useState("");
  const [ocupado, setOcupado] = useState(false);
  const [quitando, setQuitando] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const { donde } = c.ficha;

  async function hacer(que: () => Promise<void>) {
    setOcupado(true);
    setError(null);
    await que().catch((e) => setError(explicarBases(e)));
    await alCambiar();
    setOcupado(false);
  }

  function abrir(e: FormEvent) {
    e.preventDefault();
    const suya = donde.tipo === "Servidor" && clave !== "" ? clave : null;
    setClave("");
    void hacer(() => puente.basesAbrir(c.id, suya));
  }

  return (
    <>
      <h2>{c.ficha.nombre}</h2>
      <p>
        {t.clases[claseDe(donde)]} · {lugar(c.ficha)}
        {c.ficha.solo_lectura && ` · ${t.soloLectura}`}
      </p>
      {donde.tipo === "Servidor" && donde.dato.cifrado === "Ninguno" && !deEsteEquipo(donde.dato.servidor) && <p>{t.cifradoDetalle.Ninguno}</p>}
      {!c.abierta && (
        <form className="bases-form" onSubmit={abrir}>
          {donde.tipo === "Servidor" && (
            <label className="campo">
              <span>{t.clave}</span>
              <input type="password" autoComplete="off" autoFocus value={clave} onChange={(e) => setClave(e.target.value)} />
              <small>{t.claveDetalle}</small>
            </label>
          )}
          <div className="partida-botones">
            <Boton type="submit" variante="principal" disabled={ocupado}>
              {ocupado ? t.conectando : t.conectar}
            </Boton>
          </div>
        </form>
      )}
      {error && <p role="alert">{error}</p>}
      {c.abierta && <Consultar puente={puente} conexion={c} alCerrarse={alCambiar} />}
      <Prestar valor={c.ia} sinCambios={c.ficha.solo_lectura} alElegir={(acceso) => void hacer(() => puente.basesPrestar(c.id, acceso))} />
      {quitando ? (
        <div className="partida-seguro">
          <strong>{t.seguroQuitar(c.ficha.nombre)}</strong>
          <div className="partida-botones">
            <Boton onClick={() => void hacer(() => puente.basesQuitar(c.id))}>{t.siQuitar}</Boton>
            <Boton onClick={() => setQuitando(false)}>{t.conservar}</Boton>
          </div>
        </div>
      ) : (
        <div className="partida-botones">
          {c.abierta && (
            <Boton disabled={ocupado} onClick={() => void hacer(() => puente.basesCerrar(c.id))}>
              {t.cerrar}
            </Boton>
          )}
          <Boton disabled={ocupado} onClick={alEditar}>
            {t.editar}
          </Boton>
          <Boton disabled={ocupado} onClick={() => setQuitando(true)}>
            {t.quitar}
          </Boton>
        </div>
      )}
    </>
  );
}
