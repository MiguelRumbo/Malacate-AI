import { useCallback, useEffect, useState } from "react";
import type { Contenedor, EstadoDocker, MedidaDocker } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Pestanas } from "../../ui/Pestanas";
import { useRepetir } from "../../ui/useRepetir";
import "../../ui/Partida.css";
import { explicarDocker } from "./explicar";
import { Imagenes } from "./Imagenes";
import { VerContenedor } from "./VerContenedor";
import "./Docker.css";

const t = textos.docker;
const PARTES = (["contenedores", "imagenes"] as const).map((id) => ({ id, nombre: t.partes[id] }));

/** Por proyecto de Compose; los sueltos al final. */
function porGrupo(lista: Contenedor[]) {
  const grupos = new Map<string, Contenedor[]>();
  for (const c of [...lista].sort((a, b) => a.nombre.localeCompare(b.nombre))) grupos.set(c.grupo ?? "", [...(grupos.get(c.grupo ?? "") ?? []), c]);
  return [...grupos].sort(([a], [b]) => (a === "" ? 1 : b === "" ? -1 : a.localeCompare(b)));
}

export function Docker({ puente }: { puente: Puente }) {
  const [estado, setEstado] = useState<EstadoDocker | null>(null);
  const [parte, setParte] = useState<"contenedores" | "imagenes">("contenedores");
  const [lista, setLista] = useState<Contenedor[] | null>(null);
  const [medidas, setMedidas] = useState<MedidaDocker[]>([]);
  const [elegido, setElegido] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const mirar = useCallback(() => {
    setError(null);
    setEstado(null);
    void puente.dockerEstado().then(setEstado, (e) => setError(explicarDocker(e)));
  }, [puente]);
  useEffect(mirar, [mirar]);

  const releer = useCallback(async () => {
    try {
      setLista(await puente.dockerContenedores());
      setError(null);
    } catch (e) {
      setError(explicarDocker(e));
    }
  }, [puente]);

  const listo = estado?.tipo === "Listo" ? estado.dato : null;
  const enLista = listo !== null && parte === "contenedores";
  useRepetir(enLista ? "lista" : null, 4000, releer);
  const alguno = lista?.some((c) => c.marcha === "Corriendo") ?? false;
  // Sin las medidas lo demás sigue sirviendo.
  useRepetir(enLista && alguno ? "medidas" : null, 4000, () => puente.dockerMedidas().then(setMedidas, () => setMedidas([])));

  const visto = lista?.find((c) => c.id === elegido);

  return (
    <>
      <header className="app-cabecera">
        <h1>{t.titulo}</h1>
        <span className="docker-entorno">{listo && t.version(listo.version, listo.contexto)}</span>
        {listo && <Pestanas juntas etiqueta={t.titulo} opciones={PARTES} valor={parte} alElegir={setParte} />}
      </header>
      {listo?.remoto && <p className="docker-remoto">{t.remoto(listo.remoto)}</p>}
      {!listo && (
        <div className="docker-aviso">
          {!estado && !error && <p>{t.buscando}</p>}
          {estado?.tipo === "SinPrograma" && <p>{t.sinPrograma}</p>}
          {estado?.tipo === "SinServicio" && (
            <>
              <p>{t.sinServicio}</p>
              <p>{t.fallo(estado.dato)}</p>
            </>
          )}
          {error && <p role="alert">{error}</p>}
          {(estado || error) && <Boton onClick={mirar}>{t.otraVez}</Boton>}
        </div>
      )}
      {listo && parte === "imagenes" && <Imagenes puente={puente} />}
      {enLista && (
        <div className="partida">
          <nav className="partida-lista" aria-label={t.partes.contenedores}>
            {error && <p role="alert">{error}</p>}
            {!lista && !error && <p>{t.buscando}</p>}
            {lista?.length === 0 && <p>{t.sinContenedores}</p>}
            {porGrupo(lista ?? []).map(([grupo, suyos], _, todos) => (
              <section key={grupo}>
                {(grupo !== "" || todos.length > 1) && <h2>{grupo || t.sinGrupo}</h2>}
                <ul>
                  {suyos.map((c) => (
                    <li key={c.id}>
                      <button type="button" aria-current={c.id === elegido ? "true" : undefined} onClick={() => setElegido(c.id)}>
                        <span>{c.nombre}</span>
                        <small>{t.marcha[c.marcha]}</small>
                      </button>
                    </li>
                  ))}
                </ul>
              </section>
            ))}
          </nav>
          <div className="partida-detalle">
            {visto ? <VerContenedor key={visto.id} puente={puente} contenedor={visto} medida={medidas.find((m) => m.id === visto.id)} alCambiar={releer} /> : lista && lista.length > 0 && <p>{t.elige}</p>}
          </div>
        </div>
      )}
    </>
  );
}
