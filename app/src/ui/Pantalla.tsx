import type { ReactNode } from "react";
import { Cifras } from "./Cifras";
import "./Pantalla.css";

/** Lo que una pantalla recibe de donde vive: su nombre, y las partes del proyecto o del hilo. */
export type Marco = { sobre: ReactNode; pestanas?: ReactNode };

type Props = Marco & {
  /** Lo que hay que saber o decidir. Una frase corta por pantalla. */
  dato: ReactNode;
  detalle?: ReactNode;
  /** El dato cambia solo, sin que la persona pase a otra cosa; con otra clave ya es otra. */
  enVivo?: string;
  acciones?: ReactNode;
  /** Las partes de esta pantalla, a la derecha de las del proyecto. */
  aparte?: ReactNode;
  /** Ocupa justo el alto de la ventana: lo de adentro se recorre, la pantalla no. */
  fija?: boolean;
  /** El encabezado en un renglón, para dejar lugar a lo que se lee. */
  corta?: boolean;
  /** Las tarjetas quedan abajo y dejan ver la imagen. */
  abajo?: boolean;
  /** Lo que se despliega a la derecha; `null`, plegado. Con él, plegar y desplegar no vuelve a dibujar lo demás. */
  lateral?: ReactNode;
  className?: string;
  children?: ReactNode;
};

/** Toda pantalla: el dato que domina, sueltos sobre la imagen, y debajo sus tarjetas. */
export function Pantalla({ sobre, dato, detalle, enVivo, acciones, pestanas, aparte, fija, corta, abajo, lateral, className = "", children }: Props) {
  const cuerpo = <div className="pantalla-cuerpo">{children}</div>;
  return (
    <div className={`pantalla ${fija ? "fija" : ""} ${corta ? "corta" : ""} ${abajo ? "abajo" : ""} ${className}`}>
      <header className={`cabeza ${corta ? "vidrio denso" : ""}`}>
        <div className="cabeza-texto">
          <p className="cabeza-sobre">{sobre}</p>
          <h1>{typeof dato === "string" ? <Cifras key={enVivo} texto={dato} descifra={enVivo !== undefined} /> : dato}</h1>
          {detalle && <p className="cabeza-detalle">{detalle}</p>}
        </div>
        {corta && pestanas}
        {acciones && <div className="cabeza-acciones">{acciones}</div>}
      </header>
      {!corta && (pestanas || aparte) && (
        <div className="pantalla-partes">
          {pestanas}
          {aparte}
        </div>
      )}
      {lateral === undefined ? (
        cuerpo
      ) : (
        <div className="pantalla-medio">
          {cuerpo}
          {lateral}
        </div>
      )}
    </div>
  );
}
