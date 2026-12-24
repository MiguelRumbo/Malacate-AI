import { MousePointerClick, X } from "lucide-react";
import { useCallback, useEffect, useRef, useState, type FormEvent, type ReactNode } from "react";
import type { Senalado, Vista } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Imagen } from "../../ui/Imagen";
import { Interruptor } from "../../ui/Interruptor";
import { recordado, recordar } from "../../ui/recordar";
import "./navegador.css";

const t = textos.navegador;
/** Mientras se señala, seguido; si no, solo para saber si la ventana sigue abierta. */
const SEGUIDO = 400;
const DE_VEZ_EN_CUANDO = 2000;

const cerrada: Vista = { pagina: null, senalando: false, senalado: null, detenida: null };

function explicarVista(error: unknown) {
  const { tipo, dato } = (error ?? {}) as { tipo?: string; dato?: string };
  if (tipo === "Fallo") return t.errores.Fallo(visible(dato ?? ""));
  const fijo = t.errores[tipo as "Apagado" | "Afuera" | "Cerrada" | "Tarde"];
  return fijo ?? explicar(error);
}

type Props = {
  puente: Puente;
  proyecto: number;
  hilo: number;
  /** Guardó una nota: la lista de abajo se vuelve a leer. */
  alAnotar: () => void;
  /** Manda ya las notas al hilo. `null`: ninguna IA se puede usar ahora. */
  pedir: (() => Promise<void>) | null;
  /** Una IA trabaja en este hilo. */
  trabaja: boolean;
  /** El hilo cambia los archivos de su copia, no los del proyecto. */
  enCopia: boolean;
  children: ReactNode;
};

/** Maneja la ventana aparte donde se ve la página. Se usa con `key` del hilo. */
export function Navegador({ puente, proyecto, hilo, alAnotar, pedir, trabaja, enCopia, children }: Props) {
  const clave = `vista.${proyecto}`;
  const [direccion, setDireccion] = useState(() => String(recordado(clave) ?? ""));
  const [servidores, setServidores] = useState<number[] | null>(null);
  const [vista, setVista] = useState<Vista>(cerrada);
  const [senalado, setSenalado] = useState<Senalado | null>(null);
  const [foto, setFoto] = useState<number | null>(null);
  const [detenida, setDetenida] = useState<string | null>(null);
  const [texto, setTexto] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [recarga, setRecarga] = useState(() => recordado(`${clave}.recarga`) !== false);
  const trabajaba = useRef(trabaja);

  const buscar = useCallback(() => void puente.vistaServidores().then(setServidores, () => setServidores([])), [puente]);
  useEffect(buscar, [buscar]);

  const abierta = vista.pagina !== null;
  useEffect(() => {
    let vivo = true;
    let reloj: ReturnType<typeof setTimeout>;
    const leer = () =>
      puente.vistaLeer().then(
        (v) => {
          if (!vivo) return;
          setVista(v);
          if (v.senalado) setSenalado(v.senalado);
          if (v.detenida) setDetenida(v.detenida);
          if (v.pagina !== null) reloj = setTimeout(leer, v.senalando ? SEGUIDO : DE_VEZ_EN_CUANDO);
        },
        // Una página ocupada puede tardar: se vuelve a preguntar.
        () => vivo && (reloj = setTimeout(leer, DE_VEZ_EN_CUANDO)),
      );
    void leer();
    return () => {
      vivo = false;
      clearTimeout(reloj);
    };
  }, [puente, abierta, vista.senalando]);

  useEffect(() => {
    setFoto(null);
    if (!senalado) return;
    let vivo = true;
    // La nota sirve igual sin ella.
    puente.vistaFoto(proyecto).then(
      (id) => vivo && setFoto(id),
      () => undefined,
    );
    return () => void (vivo = false);
  }, [puente, proyecto, senalado]);

  // Para ver el cambio en cuanto la IA acaba. Una página que se recarga sola no pierde nada con otra vez.
  useEffect(() => {
    const acabo = trabajaba.current && !trabaja;
    trabajaba.current = trabaja;
    if (acabo && abierta && recarga && !vista.senalando) void puente.vistaRecargar().catch(() => {});
  }, [puente, trabaja, abierta, recarga, vista.senalando]);

  async function hacer(que: () => Promise<void>) {
    setError(null);
    try {
      await que();
    } catch (e) {
      setError(explicarVista(e));
    }
  }

  const abrir = (cual: string) =>
    hacer(async () => {
      setDetenida(null);
      const nueva = await puente.vistaAbrir(cual);
      setVista(nueva);
      setDireccion(nueva.pagina ?? cual);
      recordar(clave, nueva.pagina ?? cual);
    });
  const senalar = (si: boolean) =>
    hacer(async () => {
      if (si) setSenalado(null);
      await puente.vistaSenalar(si);
      setVista((v) => ({ ...v, senalando: si }));
    });
  const anotar = (e: FormEvent, ya: (() => Promise<void>) | null = null) => {
    e.preventDefault();
    if (!senalado || !texto.trim()) return;
    void hacer(async () => {
      await puente.anotar(hilo, { tipo: "Elemento", dato: { ...senalado, imagen: foto } }, texto);
      setSenalado(null);
      setTexto("");
      await ya?.();
      alAnotar();
    });
  };

  return (
    <div className="navegador">
      <p>{t.detalle}</p>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          if (direccion.trim()) void abrir(direccion);
        }}
      >
        <label className="campo">
          <span>{t.direccion}</span>
          <input type="text" value={direccion} spellCheck={false} placeholder={t.ejemplo} onChange={(e) => setDireccion(e.target.value)} />
        </label>
        <div className="navegador-botones">
          <Boton type="submit" variante={abierta ? "secundario" : "principal"} disabled={!direccion.trim()}>
            {abierta ? t.ir : t.abrir}
          </Boton>
          {abierta && <Boton onClick={() => void hacer(() => puente.vistaCerrar().then(() => (setVista(cerrada), setDetenida(null))))}>{t.cerrar}</Boton>}
        </div>
      </form>
      {!abierta && servidores && (
        <div className="navegador-servidores">
          {servidores.length > 0 ? (
            servidores.map((puerto) => (
              <Boton key={puerto} onClick={() => void abrir(String(puerto))}>
                localhost:{puerto}
              </Boton>
            ))
          ) : (
            <p>{t.sinServidores}</p>
          )}
          <Boton onClick={buscar}>{t.buscar}</Boton>
        </div>
      )}
      {error && <p role="alert">{error}</p>}
      {detenida && <p role="status">{t.detenida(visible(detenida))}</p>}
      {abierta && (
        <Boton variante={vista.senalando ? "secundario" : "principal"} onClick={() => void senalar(!vista.senalando)}>
          {vista.senalando ? <X size={16} aria-hidden="true" /> : <MousePointerClick size={16} aria-hidden="true" />}
          {vista.senalando ? t.dejar : t.senalar}
        </Boton>
      )}
      {vista.senalando && <p role="status">{t.senalando}</p>}
      {abierta && (
        <div className="navegador-recarga">
          <Interruptor etiqueta={t.recarga} encendido={recarga} alCambiar={() => (setRecarga(!recarga), recordar(`${clave}.recarga`, !recarga))} />
          <span>{t.recarga}</span>
        </div>
      )}
      {abierta && enCopia && <p>{t.enCopia}</p>}
      {senalado && (
        <form className="navegador-nota" onSubmit={anotar}>
          <strong>{visible(senalado.nombre)}</strong>
          <code>{visible(senalado.selector)}</code>
          {foto !== null && (
            <div className="navegador-foto">
              <Imagen entera leer={puente.imagen} id={foto} nombre={t.foto} />
              <Boton onClick={() => setFoto(null)}>{t.sinFoto}</Boton>
            </div>
          )}
          <textarea aria-label={t.nota} placeholder={t.nota} rows={3} autoFocus value={texto} onChange={(e) => setTexto(e.target.value)} />
          <div className="navegador-botones">
            <Boton type="submit" variante="principal" disabled={!texto.trim()}>
              {t.agregar}
            </Boton>
            {pedir && (
              <Boton disabled={!texto.trim()} onClick={(e) => anotar(e, pedir)}>
                {t.pedirYa}
              </Boton>
            )}
            <Boton onClick={() => setSenalado(null)}>{t.descartar}</Boton>
          </div>
        </form>
      )}
      {children}
    </div>
  );
}
