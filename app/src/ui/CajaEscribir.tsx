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
};

export function CajaEscribir({ alEnviar, trabajando, alDetener, controles, estado }: Props) {
  const [texto, setTexto] = useState("");
  const [fallo, setFallo] = useState(false);
  const enviando = useRef(false);

  async function enviar() {
    if (!texto.trim() || enviando.current) return;
    enviando.current = true;
    setFallo(false);
    try {
      await alEnviar(texto);
      // Si se siguió escribiendo mientras salía, no se borra.
      setTexto((ahora) => (ahora === texto ? "" : ahora));
    } catch {
      setFallo(true);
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
    <div className="caja">
      <div className="caja-texto">
        <textarea
          aria-label={textos.caja.etiqueta}
          placeholder={trabajando ? textos.caja.marcadorTrabajando : textos.caja.marcador}
          rows={Math.min(8, texto.split("\n").length)}
          value={texto}
          onChange={(e) => setTexto(e.target.value)}
          onKeyDown={tecla}
        />
        {estado && <span className="caja-estado">{estado}</span>}
      </div>
      {fallo && <p role="alert">{textos.caja.noSeEnvio}</p>}
      <div className="caja-controles">
        {controles}
        {trabajando ? (
          <Boton variante="principal" className="caja-boton" aria-label={textos.caja.detener} title={textos.caja.detener} onClick={alDetener}>
            <Square size={14} aria-hidden="true" />
          </Boton>
        ) : (
          <Boton variante="principal" className="caja-boton" aria-label={textos.caja.enviar} title={textos.caja.enviar} onClick={() => void enviar()}>
            <ArrowUp size={18} aria-hidden="true" />
          </Boton>
        )}
      </div>
    </div>
  );
}
