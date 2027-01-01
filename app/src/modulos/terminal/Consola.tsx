import type { Terminal as Xterm } from "@xterm/xterm";
import { SquareTerminal } from "lucide-react";
import { useEffect, useRef, useState, type ReactNode } from "react";
import type { Tamano } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Tarjeta } from "../../ui/Tarjeta";
import { colores, conEstilos } from "./pinta";
import "@xterm/xterm/css/xterm.css";
import "./consola.css";

const t = textos.consola;
/** Mientras no se sabe cuánto cabe. */
const INICIAL: Tamano = { columnas: 80, filas: 24 };

type Situacion = "buscando" | "cerrada" | "abierta" | "acabo";

const decir = (e: unknown) => {
  const { tipo, dato } = (e ?? {}) as { tipo?: string; dato?: unknown };
  return tipo === "Apagada" ? t.apagada : tipo === "MuyLargo" ? t.muyLargo : tipo === "NoAbrio" ? t.noAbrio(String(dato)) : explicar(e);
};

/** La consola de la persona en la carpeta del hilo. Sigue corriendo aunque no se vea. Se usa con `key` del hilo. */
export function Consola({ puente, hilo, partes }: { puente: Puente; hilo: number; /** Para pasar a lo que corrieron las IAs. */ partes?: ReactNode }) {
  const caja = useRef<HTMLDivElement>(null);
  const [situacion, setSituacion] = useState<Situacion>("buscando");
  const [error, setError] = useState<string | null>(null);
  /** Cambia con cada consola nueva. */
  const [vez, setVez] = useState(0);

  useEffect(() => {
    let vivo = true;
    let consola: Xterm | null = null;
    let soltar = () => {};
    // De una en una: lo escrito llega en su orden.
    let cola = Promise.resolve();
    const fallo = (e: unknown) => {
      if (vivo) setError(decir(e));
    };

    async function montar(primero: string) {
      const { Terminal } = await import("@xterm/xterm");
      if (!vivo || !caja.current) return;
      const hoja = caja.current;
      const una = new Terminal({
        ...{ cols: INICIAL.columnas, rows: INICIAL.filas },
        fontFamily: getComputedStyle(hoja).fontFamily,
        fontSize: 13,
        lineHeight: 1.25,
        scrollback: 5000,
        minimumContrastRatio: 4.5,
        theme: colores(hoja),
        // Un enlace en la salida no abre nada: puede decir una cosa y llevar a otra.
        linkHandler: { activate: () => {} },
      });
      consola = una;
      const sinEstilos = conEstilos(hoja);
      una.open(hoja);
      una.textarea?.setAttribute("aria-label", t.escribir);
      // De cada letra, una vez: al cambiar de tamaño, lo dibujado tarda en coincidir con las columnas.
      let ancho = 0;
      let alto = 0;
      const ajustar = () => {
        const pantalla = hoja.querySelector(".xterm-screen")?.getBoundingClientRect();
        if (!ancho && pantalla) [ancho, alto] = [pantalla.width / una.cols, pantalla.height / una.rows];
        if (!ancho || !hoja.clientWidth) return;
        const tamano = { columnas: Math.max(20, Math.floor((hoja.clientWidth - 14) / ancho)), filas: Math.max(4, Math.floor((hoja.clientHeight - 16) / alto)) };
        if (tamano.columnas === una.cols && tamano.filas === una.rows) return;
        una.resize(tamano.columnas, tamano.filas);
        void puente.ajustarTerminal(hilo, tamano).catch(() => {});
      };
      const tema = matchMedia("(prefers-color-scheme: dark)");
      const alCambiar = () => (una.options.theme = colores(hoja));
      tema.addEventListener("change", alCambiar);
      const mide = new ResizeObserver(ajustar);
      mide.observe(hoja);
      // Con algo elegido, Ctrl+C copia; pegar lo hace la ventana.
      una.attachCustomKeyEventHandler((e) => {
        const conControl = (e.ctrlKey || e.metaKey) && !e.altKey;
        return !(conControl && ((e.code === "KeyC" && una.hasSelection()) || e.code === "KeyV"));
      });
      soltar = () => {
        mide.disconnect();
        tema.removeEventListener("change", alCambiar);
        sinEstilos();
        una.dispose();
      };
      await new Promise<void>((listo) => una.write(primero, listo));
      // Después de repasar lo viejo: si no, la consola contestaría otra vez preguntas ya contestadas.
      una.onData((texto) => {
        cola = cola.then(() => puente.escribirTerminal(hilo, texto).catch(fallo));
      });
      ajustar();
      una.focus();
    }

    (async () => {
      let desde = 0;
      for (;;) {
        const tramo = await puente.leerTerminal(hilo, desde);
        if (!vivo) return;
        if (!consola) {
          setSituacion("abierta");
          await montar(tramo.texto);
        } else if (tramo.texto) {
          const una: Xterm = consola;
          await new Promise<void>((listo) => una.write(tramo.texto, listo));
        }
        desde = tramo.hasta;
        if (tramo.fin) {
          if (vivo) setSituacion("acabo");
          return;
        }
      }
    })().catch((e) => {
      if (!vivo) return;
      setSituacion("cerrada");
      if ((e as { tipo?: string }).tipo !== "NoExiste") fallo(e);
    });
    return () => {
      vivo = false;
      soltar();
    };
  }, [puente, hilo, vez]);

  async function abrir() {
    setError(null);
    try {
      await puente.abrirTerminal(hilo, INICIAL);
      setSituacion("buscando");
      setVez((v) => v + 1);
    } catch (e) {
      setError(decir(e));
    }
  }

  const cerrada = situacion === "cerrada";
  return (
    <Tarjeta vidrio="denso" className="consola">
      <header className="consola-cabeza">
        {partes}
        {situacion === "acabo" && <small>{t.acabo}</small>}
        {situacion === "acabo" ? (
          <Boton onClick={() => void abrir()}>{t.otra}</Boton>
        ) : (
          situacion === "abierta" && (
            <Boton title={t.cerrarDetalle} onClick={() => void puente.cerrarTerminal(hilo).then(() => setVez((v) => v + 1), (e) => setError(decir(e)))}>
              {t.cerrar}
            </Boton>
          )
        )}
      </header>
      {cerrada ? (
        <div className="consola-cerrada">
          <p>{t.detalle}</p>
          <Boton variante="principal" onClick={() => void abrir()}>
            <SquareTerminal size={16} aria-hidden="true" /> {t.abrir}
          </Boton>
        </div>
      ) : (
        <div className="consola-hoja" ref={caja} />
      )}
      {error && <p role="alert">{error}</p>}
    </Tarjeta>
  );
}
