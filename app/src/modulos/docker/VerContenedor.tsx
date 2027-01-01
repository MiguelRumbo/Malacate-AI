import { Pause } from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import type { Contenedor, MedidaDocker, OrdenDocker, SalidaDocker } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { visible } from "../../ui/BloqueGrana";
import { Mas } from "../../ui/Mas";
import { Pestanas } from "../../ui/Pestanas";
import { Prestar } from "../../ui/Prestar";
import { Tarjeta } from "../../ui/Tarjeta";
import { useRepetir } from "../../ui/useRepetir";
import "../../ui/Campo.css";
import { explicarDocker } from "./explicar";

const t = textos.docker;
const VISTAS = (["registros", "ejecutar"] as const).map((id) => ({ id, nombre: t.vistas[id] }));
const ORDENES: Record<Contenedor["marcha"], OrdenDocker[]> = {
  Corriendo: ["Detener", "Reiniciar", "Pausar"],
  Pausado: ["Seguir", "Detener"],
  Reiniciando: ["Detener"],
  Detenido: ["Encender", "Quitar"],
};

type Props = { puente: Puente; contenedor: Contenedor; medida: MedidaDocker | undefined; alCambiar: () => Promise<void> };

export function VerContenedor({ puente, contenedor: c, medida, alCambiar }: Props) {
  const [vista, setVista] = useState<"registros" | "ejecutar">("registros");
  const [ocupado, setOcupado] = useState(false);
  const [quitando, setQuitando] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const corre = c.marcha === "Corriendo";

  async function hacer(que: () => Promise<void>) {
    setOcupado(true);
    setError(null);
    await que().catch((e) => setError(explicarDocker(e)));
    await alCambiar();
    setOcupado(false);
  }

  function mover(orden: OrdenDocker) {
    if (orden === "Quitar" && !quitando) return setQuitando(true);
    setQuitando(false);
    void hacer(() => puente.dockerMover(c.id, orden));
  }

  const mas = ORDENES[c.marcha].slice(2);
  return (
    <Tarjeta
      vidrio="denso"
      aria-label={c.nombre}
      titulo={c.nombre}
      nota={[c.puertos && t.puertos(c.puertos), corre && medida ? t.usoDe(medida.cpu, medida.memoria) : c.detalle].filter(Boolean).join(". ")}
      aparte={
        <div className="campo-acciones">
          {ORDENES[c.marcha].slice(0, 2).map((orden) => (
            <Boton key={orden} variante={orden === "Encender" || orden === "Seguir" ? "principal" : "secundario"} disabled={ocupado} onClick={() => mover(orden)}>
              {t.ordenes[orden]}
            </Boton>
          ))}
          <Mas grupos={[mas.map((orden) => ({ id: orden, nombre: t.ordenes[orden], icono: Pause, apagada: ocupado, alElegir: () => mover(orden) }))]} />
        </div>
      }
      pie={<Prestar valor={c.ia} alElegir={(acceso) => void hacer(() => puente.dockerPrestar(c.id, acceso))} />}
    >
      {quitando && (
        <div className="casilla pregunta-seguro">
          <p>{t.seguroQuitar(c.nombre)}</p>
          <div>
            <Boton variante="grana" onClick={() => mover("Quitar")}>
              {t.siQuitar}
            </Boton>
            <Boton autoFocus onClick={() => setQuitando(false)}>
              {t.conservar}
            </Boton>
          </div>
        </div>
      )}
      {error && <p role="alert">{error}</p>}
      <div className="docker-partes">
        <Pestanas juntas etiqueta={c.nombre} opciones={VISTAS} valor={vista} alElegir={setVista} />
        {ocupado && <small role="status">{t.haciendo}</small>}
      </div>
      {vista === "registros" ? <Registros puente={puente} contenedor={c.id} corre={corre} /> : <Ejecutar puente={puente} contenedor={c.id} corre={corre} />}
    </Tarjeta>
  );
}

function Registros({ puente, contenedor, corre }: { puente: Puente; contenedor: string; corre: boolean }) {
  const [texto, setTexto] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const caja = useRef<HTMLPreElement>(null);
  // Sigue lo último mientras la persona no haya subido a leer.
  const abajo = useRef(true);

  const leer = () =>
    puente.dockerRegistros(contenedor, 300).then(
      (nuevo) => {
        setTexto(nuevo);
        setError(null);
      },
      (e) => setError(explicarDocker(e)),
    );
  // Detenido ya no escribe: con leerlo una vez basta.
  useRepetir(corre ? "corre" : "detenido", corre ? 3000 : 3_600_000, leer);
  useEffect(() => {
    if (caja.current && abajo.current) caja.current.scrollTop = caja.current.scrollHeight;
  }, [texto]);

  if (error) return <p role="alert">{error}</p>;
  if (texto === null) return <p>{t.haciendo}</p>;
  if (texto.trim() === "") return <p>{t.sinRegistros}</p>;
  return (
    <pre
      ref={caja}
      className="comando recorre docker-salida"
      tabIndex={0}
      aria-label={t.vistas.registros}
      onScroll={({ currentTarget: e }) => {
        abajo.current = e.scrollHeight - e.scrollTop - e.clientHeight < 24;
      }}
    >
      {visible(texto)}
    </pre>
  );
}

function Ejecutar({ puente, contenedor, corre }: { puente: Puente; contenedor: string; corre: boolean }) {
  const [orden, setOrden] = useState("");
  const [corriendo, setCorriendo] = useState(false);
  const [salida, setSalida] = useState<SalidaDocker | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function correr(e: FormEvent) {
    e.preventDefault();
    if (corriendo || orden.trim() === "") return;
    setCorriendo(true);
    setError(null);
    setSalida(null);
    await puente.dockerCorrer(contenedor, orden).then(setSalida, (e) => setError(explicarDocker(e)));
    setCorriendo(false);
  }

  if (!corre) return <p>{t.apagado}</p>;
  return (
    <form className="docker-orden" onSubmit={(e) => void correr(e)}>
      <div>
        <input className="entrada" type="text" spellCheck={false} autoComplete="off" aria-label={t.orden} placeholder={t.ordenEjemplo} value={orden} onChange={(e) => setOrden(e.target.value)} />
        <Boton type="submit" variante="principal" disabled={corriendo || orden.trim() === ""}>
          {corriendo ? t.ejecutando : t.ejecutar}
        </Boton>
      </div>
      <small>{t.ordenDetalle}</small>
      {error && <p role="alert">{error}</p>}
      {salida && (
        <>
          <small role="status">{t.acabo(salida.codigo)}</small>
          {salida.texto.trim() === "" ? <p>{t.sinSalida}</p> : <pre tabIndex={0} className="comando recorre docker-salida">{visible(salida.texto)}</pre>}
        </>
      )}
    </form>
  );
}
