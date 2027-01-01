import { Database, Pencil, Plus, Trash2, Unplug } from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import type { Conexion } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Mas } from "../../ui/Mas";
import { Pantalla } from "../../ui/Pantalla";
import { Prestar } from "../../ui/Prestar";
import { Tarjeta } from "../../ui/Tarjeta";
import "../../ui/Campo.css";
import { Consultar } from "./Consultar";
import { explicarBases } from "./explicar";
import { FormularioConexion } from "./FormularioConexion";
import { claseDe, deEsteEquipo } from "./palabras";
import "./Bases.css";

const t = textos.bases;

function lugar({ donde }: Conexion["ficha"]): string {
  if (donde.tipo === "Servidor") return `${donde.dato.usuario}@${donde.dato.servidor}:${donde.dato.puerto}${donde.dato.base && ` / ${donde.dato.base}`}`;
  if (donde.tipo === "Archivo") return donde.dato.ruta;
  return donde.dato.local || [donde.dato.perfil || t.perfilVacio, donde.dato.region].filter(Boolean).join(", ");
}

export function Bases({ puente }: { puente: Puente }) {
  const [lista, setLista] = useState<Conexion[] | null>(null);
  const [elegida, setElegida] = useState<number | "nueva" | null>(null);
  const [editando, setEditando] = useState(false);
  const [quitando, setQuitando] = useState(false);
  const [ocupado, setOcupado] = useState(false);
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
    setQuitando(false);
    setError(null);
  }
  async function hacer(que: () => Promise<void>) {
    setOcupado(true);
    let dicho: string | null = null;
    await que().catch((e) => (dicho = explicarBases(e)));
    await releer();
    setError(dicho);
    setOcupado(false);
  }

  const c = elegida === "nueva" ? undefined : (lista?.find((x) => x.id === elegida) ?? lista?.find((x) => x.abierta) ?? lista?.[0]);
  const nueva = (
    <Boton onClick={() => elegir("nueva")}>
      <Plus size={16} aria-hidden="true" /> {t.nueva}
    </Boton>
  );

  if (elegida === "nueva" || (c && editando))
    return (
      <Pantalla sobre={t.titulo} dato={c && editando ? c.ficha.nombre : t.nueva}>
        <Tarjeta vidrio="denso">
          <FormularioConexion
            key={c?.id ?? "nueva"}
            puente={puente}
            conexion={c}
            alCancelar={() => elegir(c?.id ?? null)}
            alGuardar={(id) => {
              elegir(id);
              void releer();
            }}
          />
        </Tarjeta>
      </Pantalla>
    );
  if (!c)
    return (
      <Pantalla sobre={t.titulo} dato={lista ? t.ninguna : textos.hilo.cargando} detalle={lista ? t.conecta : undefined} acciones={lista && nueva}>
        {error && (
          <Tarjeta>
            <p role="alert">{error}</p>
          </Tarjeta>
        )}
      </Pantalla>
    );

  const { donde } = c.ficha;
  const marco = {
    sobre: t.titulo,
    dato: c.ficha.nombre,
    detalle: <span title={lugar(c.ficha)}>{`${t.clases[claseDe(donde)]}${c.ficha.solo_lectura ? `, ${t.soloLectura.toLowerCase()}` : ""}.`}</span>,
  };
  const mas = (
    <Mas
      grupos={[
        [
          c.abierta && { id: "cerrar", nombre: t.cerrar, icono: Unplug, apagada: ocupado, alElegir: () => void hacer(() => puente.basesCerrar(c.id)) },
          { id: "editar", nombre: t.editar, detalle: lugar(c.ficha), icono: Pencil, apagada: ocupado, alElegir: () => setEditando(true) },
          { id: "quitar", nombre: t.quitar, icono: Trash2, apagada: ocupado, alElegir: () => setQuitando(true) },
        ],
      ]}
    />
  );
  const avisos = (
    <>
      {quitando && (
        <Tarjeta vidrio="denso" titulo={t.seguroQuitar(c.ficha.nombre)}>
          <div className="campo-acciones">
            <Boton variante="grana" disabled={ocupado} onClick={() => (setQuitando(false), void hacer(() => puente.basesQuitar(c.id)))}>
              {t.siQuitar}
            </Boton>
            <Boton autoFocus onClick={() => setQuitando(false)}>
              {t.conservar}
            </Boton>
          </div>
        </Tarjeta>
      )}
      {donde.tipo === "Servidor" && donde.dato.cifrado === "Ninguno" && !deEsteEquipo(donde.dato.servidor) && (
        <div className="vidrio denso aviso-suelto" role="status">
          <p>{t.cifradoDetalle.Ninguno}</p>
        </div>
      )}
    </>
  );
  const conexiones = (otras: Conexion[]) => (
    <ul className="bases-lista" aria-label={t.conexiones}>
      {otras.map((x) => (
        <li key={x.id}>
          <button type="button" className="renglon" aria-current={x.id === c.id ? "true" : undefined} onClick={() => elegir(x.id)}>
            <Database size={16} aria-hidden="true" />
            <span className="renglon-texto">
              <span>{x.ficha.nombre}</span>
              <small>
                {t.clases[claseDe(x.ficha.donde)]}, {(x.abierta ? t.abierta : t.cerrada).toLowerCase()}
              </small>
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
  const prestar = <Prestar valor={c.ia} sinCambios={c.ficha.solo_lectura} alElegir={(acceso) => void hacer(() => puente.basesPrestar(c.id, acceso))} />;

  if (c.abierta)
    return (
      <Consultar
        key={c.id}
        puente={puente}
        conexion={c}
        marco={marco}
        acciones={
          <>
            {mas}
            {nueva}
          </>
        }
        avisos={avisos}
        otras={lista!.length > 1 && conexiones(lista!.filter((x) => x.id !== c.id))}
        prestar={prestar}
        fallo={error}
        alCerrarse={releer}
      />
    );
  return (
    <Pantalla
      {...marco}
      acciones={
        <>
          {mas}
          {nueva}
        </>
      }
    >
      {avisos}
      <div className="lado-a-lado bases">
        <Tarjeta titulo={t.conexiones}>{conexiones(lista!)}</Tarjeta>
        <Tarjeta vidrio="denso" titulo={t.cerrada} nota={lugar(c.ficha)} pie={prestar}>
          <Conectar key={c.id} conServidor={donde.tipo === "Servidor"} ocupado={ocupado} alAbrir={(clave) => void hacer(() => puente.basesAbrir(c.id, clave))} />
          {error && <p role="alert">{error}</p>}
        </Tarjeta>
      </div>
    </Pantalla>
  );
}

function Conectar({ conServidor, ocupado, alAbrir }: { conServidor: boolean; ocupado: boolean; alAbrir: (clave: string | null) => void }) {
  const [clave, setClave] = useState("");
  const abrir = (e: FormEvent) => {
    e.preventDefault();
    setClave("");
    alAbrir(conServidor && clave !== "" ? clave : null);
  };
  return (
    <form className="formulario" onSubmit={abrir}>
      {conServidor && (
        <label className="campo">
          <span>{t.clave}</span>
          <input type="password" autoComplete="off" autoFocus value={clave} onChange={(e) => setClave(e.target.value)} />
          <small>{t.claveDetalle}</small>
        </label>
      )}
      <div className="campo-acciones">
        <Boton type="submit" variante="principal" disabled={ocupado}>
          {ocupado ? t.conectando : t.conectar}
        </Boton>
      </div>
    </form>
  );
}
