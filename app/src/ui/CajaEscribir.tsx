import { ArrowUp, Square } from "lucide-react";
import { useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { textos } from "../textos/es";
import { Boton } from "./Boton";
import "./CajaEscribir.css";

type Props = {
  /** Si la promesa falla, el texto se queda en la caja. */
  alEnviar: (texto: string) => unknown;
  trabajando: boolean;
  alDetener: () => void;
  controles?: ReactNode;
  estado?: string;
  marcador?: string;
  /** Qué decir si el envío falla. */
  explicar?: (error: unknown) => string;
  textoInicial?: string;
  alEscribir?: (texto: string) => void;
  /** Lo que sale con el mensaje, encima del texto. */
  adjuntos?: ReactNode;
  /** Con algo adjunto se puede enviar sin escribir. */
  sinTexto?: boolean;
  /** Vacío: se pegó algo que la ventana no supo entregar. */
  alPegarArchivos?: (archivos: File[]) => void;
};

export function CajaEscribir({ alEnviar, trabajando, alDetener, controles, estado, marcador, explicar, textoInicial = "", alEscribir, adjuntos, sinTexto = false, alPegarArchivos }: Props) {
  const [texto, setTexto] = useState(textoInicial);
  const [fallo, setFallo] = useState<string | null>(null);
  const enviando = useRef(false);
  const escrito = useRef(textoInicial);

  function escribir(nuevo: string) {
    escrito.current = nuevo;
    setTexto(nuevo);
    alEscribir?.(nuevo);
  }

  async function enviar() {
    if ((!texto.trim() && !sinTexto) || enviando.current) return;
    enviando.current = true;
    setFallo(null);
    try {
      await alEnviar(texto);
      // Si se siguió escribiendo mientras salía, no se borra.
      if (escrito.current === texto) escribir("");
    } catch (error) {
      setFallo(explicar?.(error) ?? textos.caja.noSeEnvio);
    } finally {
      enviando.current = false;
    }
  }

  function tecla(e: KeyboardEvent) {
    // 229: WebKit avisa así de una tecla que pertenece a la composición (IME).
    if (e.key !== "Enter" || e.shiftKey || e.nativeEvent.isComposing || e.keyCode === 229) return;
    e.preventDefault();
    void enviar();
  }

  return (
    <div className="caja vidrio denso">
      {adjuntos}
      <div className="caja-texto">
        <textarea
          aria-label={textos.caja.etiqueta}
          placeholder={marcador ?? (trabajando ? textos.caja.marcadorTrabajando : textos.caja.marcador)}
          rows={Math.min(8, texto.split("\n").length)}
          value={texto}
          onChange={(e) => escribir(e.target.value)}
          onKeyDown={tecla}
          onPaste={(e) => {
            const archivos = [...e.clipboardData.files];
            if (!e.clipboardData.types.length) return alPegarArchivos?.([]);
            // Copiar de una hoja de cálculo trae texto y su imagen: manda el texto.
            if (!alPegarArchivos || !archivos.length || e.clipboardData.getData("text/plain")) return;
            e.preventDefault();
            alPegarArchivos(archivos);
          }}
        />
        {estado && <span className="caja-estado">{estado}</span>}
      </div>
      {fallo && <p role="alert">{fallo}</p>}
      <div className="caja-controles">
        {controles}
        {trabajando && (
          <Boton variante="principal" className="caja-boton" aria-label={textos.caja.detener} title={textos.caja.detener} onClick={alDetener}>
            <Square size={16} aria-hidden="true" />
          </Boton>
        )}
        {(!trabajando || texto.trim() || sinTexto) && (
          <Boton variante={texto.trim() || sinTexto ? "principal" : "secundario"} className="caja-boton" aria-label={textos.caja.enviar} title={textos.caja.enviar} onClick={() => void enviar()}>
            <ArrowUp size={16} aria-hidden="true" />
          </Boton>
        )}
      </div>
    </div>
  );
}
