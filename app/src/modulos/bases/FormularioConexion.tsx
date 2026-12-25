import { useEffect, useState, type FormEvent } from "react";
import type { Cifrado, ClaseServidor, Conexion, DondeBase } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Pestanas } from "../../ui/Pestanas";
import "../../ui/Campo.css";
import { explicarBases } from "./explicar";
import { cifradoUsual, claseDe, PUERTOS, type Clase } from "./palabras";

const t = textos.bases;
const CLASES = (["Postgres", "MySql", "Archivo", "Dynamo"] as const).map((id) => ({ id, nombre: t.clases[id] }));
const CIFRADOS = (["Comprobado", "SinComprobar", "Ninguno"] as const).map((id) => ({ id, nombre: t.cifrados[id] }));

type Props = { puente: Puente; conexion: Conexion | undefined; alGuardar: (id: number) => void; alCancelar: () => void };

export function FormularioConexion({ puente, conexion, alGuardar, alCancelar }: Props) {
  const antes = conexion?.ficha.donde;
  const [clase, setClase] = useState<Clase>(antes ? claseDe(antes) : "Postgres");
  const [nombre, setNombre] = useState(conexion?.ficha.nombre ?? "");
  const [soloLectura, setSoloLectura] = useState(conexion?.ficha.solo_lectura ?? true);
  const suyo = antes?.tipo === "Servidor" ? antes.dato : null;
  const [servidor, setServidor] = useState(suyo?.servidor ?? "localhost");
  // Vacío: el de siempre de esa clase de base.
  const [puerto, setPuerto] = useState(suyo ? String(suyo.puerto) : "");
  const [base, setBase] = useState(suyo?.base ?? "");
  const [usuario, setUsuario] = useState(suyo?.usuario ?? "");
  // `null`: la persona no lo eligió y sigue al servidor.
  const [cifrado, setCifrado] = useState<Cifrado | null>(suyo?.cifrado ?? null);
  const [ruta, setRuta] = useState(antes?.tipo === "Archivo" ? antes.dato.ruta : "");
  const [dynamo, setDynamo] = useState(antes?.tipo === "Dynamo" ? antes.dato : { perfil: "", region: "", local: "" });
  const [perfiles, setPerfiles] = useState<string[]>([]);
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (clase !== "Dynamo") return;
    let vivo = true;
    // Sin la lista se escribe a mano.
    void puente.basesPerfiles().then((p) => vivo && setPerfiles(p), () => {});
    return () => void (vivo = false);
  }, [puente, clase]);

  const enServidor = clase === "Postgres" || clase === "MySql";
  const elCifrado = enServidor ? (cifrado ?? cifradoUsual(clase, servidor)) : "Comprobado";
  const listo = nombre.trim() !== "" && (enServidor ? servidor.trim() !== "" && usuario.trim() !== "" : clase !== "Archivo" || ruta.trim() !== "");

  function donde(): DondeBase {
    if (clase === "Archivo") return { tipo: "Archivo", dato: { ruta: ruta.trim() } };
    if (clase === "Dynamo") return { tipo: "Dynamo", dato: { perfil: dynamo.perfil.trim(), region: dynamo.region.trim(), local: dynamo.local.trim() } };
    const numero = puerto.trim() === "" ? PUERTOS[clase] : Number(puerto);
    return { tipo: "Servidor", dato: { clase, servidor: servidor.trim(), puerto: numero, base: base.trim(), usuario: usuario.trim(), cifrado: elCifrado } };
  }

  async function guardar(e: FormEvent) {
    e.preventDefault();
    if (!listo || ocupado) return;
    const lugar = donde();
    if (lugar.tipo === "Servidor" && !(Number.isInteger(lugar.dato.puerto) && lugar.dato.puerto > 0 && lugar.dato.puerto < 65536)) return setError(t.datos.puerto!);
    setOcupado(true);
    setError(null);
    try {
      alGuardar(await puente.basesGuardar(conexion?.id ?? null, { nombre: nombre.trim(), donde: lugar, solo_lectura: soloLectura }));
    } catch (e) {
      setError(explicarBases(e));
      setOcupado(false);
    }
  }

  const texto = (etiqueta: string, valor: string, poner: (v: string) => void, ejemplo = "", otros: { list?: string; autoFocus?: boolean; inputMode?: "numeric"; maxLength?: number } = {}) => (
    <label className="campo">
      <span>{etiqueta}</span>
      <input type="text" spellCheck={false} autoComplete="off" placeholder={ejemplo} value={valor} onChange={(e) => poner(e.target.value)} {...otros} />
    </label>
  );

  return (
    <form className="bases-form" onSubmit={(e) => void guardar(e)}>
      <h2>{conexion?.ficha.nombre ?? t.nueva}</h2>
      <Pestanas juntas etiqueta={t.clase} opciones={CLASES} valor={clase} alElegir={setClase} />
      {texto(t.nombre, nombre, setNombre, t.nombreEjemplo, { autoFocus: true, maxLength: 60 })}
      {enServidor && (
        <>
          <div className="bases-servidor">
            {texto(t.servidor, servidor, setServidor)}
            {texto(t.puerto, puerto, setPuerto, String(PUERTOS[clase as ClaseServidor]), { inputMode: "numeric", maxLength: 5 })}
          </div>
          {texto(t.base, base, setBase, t.baseVacia)}
          {texto(t.usuario, usuario, setUsuario)}
          <div className="campo">
            <span>{t.cifrado}</span>
            <Pestanas juntas etiqueta={t.cifrado} opciones={CIFRADOS} valor={elCifrado} alElegir={setCifrado} />
            <small>{t.cifradoDetalle[elCifrado]}</small>
          </div>
        </>
      )}
      {clase === "Archivo" && (
        <div className="bases-archivo">
          {texto(t.archivo, ruta, setRuta)}
          <Boton onClick={() => void puente.basesElegirArchivo().then((r) => r && setRuta(r), (e) => setError(explicarBases(e)))}>{t.elegirArchivo}</Boton>
        </div>
      )}
      {clase === "Dynamo" && (
        <>
          <p>{t.dynamoDetalle}</p>
          {texto(t.perfil, dynamo.perfil, (perfil) => setDynamo({ ...dynamo, perfil }), t.perfilVacio, { list: "bases-perfiles" })}
          <datalist id="bases-perfiles">
            {perfiles.map((p) => (
              <option key={p} value={p} />
            ))}
          </datalist>
          {texto(t.region, dynamo.region, (region) => setDynamo({ ...dynamo, region }), t.regionVacia)}
          {texto(t.local, dynamo.local, (local) => setDynamo({ ...dynamo, local }), t.localEjemplo)}
        </>
      )}
      <div className="bases-interruptor">
        <Interruptor etiqueta={t.soloLectura} encendido={soloLectura} alCambiar={() => setSoloLectura(!soloLectura)} />
        <span>{t.soloLectura}</span>
      </div>
      <p>{!soloLectura ? t.conCambiosDetalle : clase === "Dynamo" ? t.soloLecturaDynamo : t.soloLecturaDetalle}</p>
      {error && <p role="alert">{error}</p>}
      <div className="partida-botones">
        <Boton type="submit" variante="principal" disabled={!listo || ocupado}>
          {t.guardar}
        </Boton>
        <Boton onClick={alCancelar}>{t.cancelar}</Boton>
      </div>
    </form>
  );
}
