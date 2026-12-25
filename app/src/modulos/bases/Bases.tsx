import { useCallback, useEffect, useState } from "react";
import type { Conexion } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import "../../ui/Partida.css";
import { explicarBases } from "./explicar";
import { FormularioConexion } from "./FormularioConexion";
import { claseDe } from "./palabras";
import { VerConexion } from "./VerConexion";
import "./Bases.css";

const t = textos.bases;

export function Bases({ puente }: { puente: Puente }) {
  const [lista, setLista] = useState<Conexion[] | null>(null);
  const [elegida, setElegida] = useState<number | "nueva" | null>(null);
  const [editando, setEditando] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const releer = useCallback(
    () =>
      puente.basesConexiones().then(
        (l) => {
          setLista(l);
          setError(null);
        },
        (e) => setError(explicarBases(e)),
      ),
    [puente],
  );
  useEffect(() => void releer(), [releer]);

  function elegir(cual: number | "nueva" | null) {
    setElegida(cual);
    setEditando(false);
  }

  const vista = lista?.find((c) => c.id === elegida);
  return (
    <>
      <header className="app-cabecera">
        <h1>{t.titulo}</h1>
      </header>
      <div className="partida">
        <nav className="partida-lista" aria-label={t.titulo}>
          <Boton onClick={() => elegir("nueva")}>{t.nueva}</Boton>
          {error && <p role="alert">{error}</p>}
          {lista?.length === 0 && <p>{t.ninguna}</p>}
          <ul>
            {lista?.map((c) => (
              <li key={c.id}>
                <button type="button" aria-current={c.id === elegida ? "true" : undefined} onClick={() => elegir(c.id)}>
                  <span>{c.ficha.nombre}</span>
                  <small>
                    {t.clases[claseDe(c.ficha.donde)]} · {c.abierta ? t.abierta : t.cerrada}
                  </small>
                </button>
              </li>
            ))}
          </ul>
        </nav>
        <div className="partida-detalle">
          {elegida === "nueva" || (vista && editando) ? (
            <FormularioConexion
              key={elegida}
              puente={puente}
              conexion={vista}
              alCancelar={() => elegir(vista?.id ?? null)}
              alGuardar={(id) => {
                elegir(id);
                void releer();
              }}
            />
          ) : vista ? (
            <VerConexion key={vista.id} puente={puente} conexion={vista} alCambiar={releer} alEditar={() => setEditando(true)} />
          ) : (
            lista && lista.length > 0 && <p>{t.elige}</p>
          )}
        </div>
      </div>
    </>
  );
}
