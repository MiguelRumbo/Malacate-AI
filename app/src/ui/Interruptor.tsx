import "./Interruptor.css";

type Props = { etiqueta: string; encendido: boolean; disabled?: boolean; alCambiar: () => void };

export function Interruptor({ etiqueta, encendido, disabled, alCambiar }: Props) {
  return <button type="button" role="switch" className="interruptor" aria-label={etiqueta} aria-checked={encendido} disabled={disabled} onClick={alCambiar} />;
}
