import { Box, Layers, RefreshCw } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import type { Contenedor, EstadoDocker, MedidaDocker } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { MarcaEstado } from "../../ui/MarcaEstado";
import { Mas } from "../../ui/Mas";
import { Pantalla } from "../../ui/Pantalla";
import { Tarjeta } from "../../ui/Tarjeta";
import { useRepetir } from "../../ui/useRepetir";
import { explicarDocker } from "./explicar";
import { Imagenes } from "./Imagenes";
import { VerContenedor } from "./VerContenedor";
import "./Docker.css";

const t = textos.docker;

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
  const corren = lista?.filter((c) => c.marcha === "Corriendo").length ?? 0;
  // Sin las medidas lo demás sigue sirviendo.
  useRepetir(enLista && corren > 0 ? "medidas" : null, 4000, () => puente.dockerMedidas().then(setMedidas, () => setMedidas([])));

  const grupos = porGrupo(lista ?? []);
  const visto = lista?.find((c) => c.id === elegido) ?? grupos[0]?.[1][0];
  const prestados = lista?.filter((c) => c.ia !== "Nada").length ?? 0;
  const ias = prestados ? t.losVen(prestados) : t.ningunaLosVe;

  if (!listo)
    return (
      <Pantalla sobre={t.titulo} dato={!estado && !error ? t.buscando : t.noEsta}>
        {(estado || error) && (
          <Tarjeta vidrio="denso" pie={<Boton onClick={mirar}>{t.otraVez}</Boton>}>
            {estado?.tipo === "SinPrograma" && <p>{t.sinPrograma}</p>}
            {estado?.tipo === "SinServicio" && (
              <>
                <p>{t.sinServicio}</p>
                <p className="apoyo">{t.fallo(estado.dato)}</p>
              </>
            )}
            {error && <p role="alert">{error}</p>}
          </Tarjeta>
        )}
      </Pantalla>
    );
  return (
    <Pantalla
      fija
      sobre={t.titulo}
      dato={parte === "imagenes" ? t.partes.imagenes : lista ? t.corren(corren) : t.buscando}
      detalle={listo.remoto ? t.remoto(listo.remoto) : parte === "imagenes" ? t.version(listo.version, listo.contexto) : ias}
      acciones={
        parte === "imagenes" ? (
          <Boton onClick={() => setParte("contenedores")}>{t.volver}</Boton>
        ) : (
          <Mas
            grupos={[
              [
                { id: "imagenes", nombre: t.partes.imagenes, detalle: t.version(listo.version, listo.contexto), icono: Layers, alElegir: () => setParte("imagenes") },
                { id: "leer", nombre: t.releer, icono: RefreshCw, alElegir: () => void releer() },
              ],
            ]}
          />
        )
      }
    >
      {parte === "imagenes" ? (
        <Imagenes puente={puente} />
      ) : (
        <div className="lado-a-lado docker">
          <Tarjeta titulo={t.partes.contenedores} className="recorre">
            {error && <p role="alert">{error}</p>}
            {lista?.length === 0 && <p>{t.sinContenedores}</p>}
            {grupos.map(([grupo, suyos], _, todos) => (
              <section key={grupo} aria-label={grupo || t.sinGrupo}>
                {todos.length > 1 && <p className="apoyo docker-grupo">{grupo || t.sinGrupo}</p>}
                <ul className="docker-lista">
                  {suyos.map((c) => (
                    <li key={c.id}>
                      <button type="button" className="renglon" aria-current={c.id === visto?.id ? "true" : undefined} onClick={() => setElegido(c.id)}>
                        <Box size={16} aria-hidden="true" />
                        <span className="renglon-texto">
                          <span>{c.nombre}</span>
                          <small>{c.imagen}</small>
                        </span>
                        <MarcaEstado marca={c.marcha === "Corriendo" ? "trabajando" : "pausa"} />
                        <small>{t.marcha[c.marcha]}</small>
                      </button>
                    </li>
                  ))}
                </ul>
              </section>
            ))}
          </Tarjeta>
          {visto && <VerContenedor key={visto.id} puente={puente} contenedor={visto} medida={medidas.find((m) => m.id === visto.id)} alCambiar={releer} />}
        </div>
      )}
    </Pantalla>
  );
}
