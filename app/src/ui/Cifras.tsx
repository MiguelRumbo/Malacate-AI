import { useEffect, useRef, useState } from "react";
import { CAMBIO, seMueve } from "./movimiento";
import "./Cifras.css";

const LETRAS = "abcdefghijklmnopqrstuvwxyz";
const trozos = (texto: string) => texto.match(/\d+|\D+/g) ?? [];
const numeros = (texto: string) => trozos(texto).filter((x) => /\d/.test(x));

/** De un dígito a otro, pasando por los de en medio. */
function Rueda({ de, a }: { de: number; a: number }) {
  const pasos = Math.abs(a - de);
  const fila = Array.from({ length: pasos + 1 }, (_, i) => Math.min(de, a) + i);
  return (
    <span className="rueda">
      <span className={a < de ? "baja" : undefined} style={{ "--pasos": pasos } as React.CSSProperties}>
        {fila.map((n) => (
          <span key={n}>{n}</span>
        ))}
      </span>
    </span>
  );
}

function Ruedan({ de, a }: { de: string; a: string }) {
  const antes = numeros(de);
  let van = 0;
  return trozos(a).map((x, i) => {
    if (!/\d/.test(x)) return x;
    const viejo = antes[van++]!.padStart(x.length, "0").slice(-x.length);
    return [...x].map((d, n) => (viejo[n] === d ? d : <Rueda key={`${i} ${n}`} de={Number(viejo[n])} a={Number(d)} />));
  });
}

/** Las letras se acomodan de izquierda a derecha hasta decir lo nuevo. */
function Descifra({ texto }: { texto: string }) {
  const caja = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    const desde = performance.now();
    const reloj = setInterval(() => {
      const van = ((performance.now() - desde) / CAMBIO) * texto.length;
      if (caja.current) caja.current.textContent = [...texto].map((c, i) => (i < van || c === " " ? c : LETRAS[Math.floor(Math.random() * LETRAS.length)])).join("");
    }, 32);
    return () => clearInterval(reloj);
  }, [texto]);
  return <span ref={caja}>{texto}</span>;
}

/**
 * Un texto que puede cambiar a la vista. Si trae cifras, ruedan hasta la nueva («number odometer»); si no y `descifra`, sus letras
 * se acomodan («text decode»). Quieto es texto común, y los lectores de pantalla solo oyen el nuevo.
 */
export function Cifras({ texto, descifra = false }: { texto: string; descifra?: boolean }) {
  const [actual, setActual] = useState(texto);
  const [antes, setAntes] = useState<string | null>(null);
  if (texto !== actual) {
    setActual(texto);
    setAntes(seMueve() ? actual : null);
  }
  useEffect(() => {
    if (antes === null) return;
    const reloj = setTimeout(() => setAntes(null), CAMBIO + 40);
    return () => clearTimeout(reloj);
  }, [antes, texto]);
  const ruedan = antes !== null && numeros(texto).length > 0 && numeros(antes).length === numeros(texto).length;
  if (antes === null || (!ruedan && !descifra)) return <>{texto}</>;
  return (
    <>
      <span className="solo-lectores">{texto}</span>
      <span aria-hidden="true">{ruedan ? <Ruedan de={antes} a={texto} /> : <Descifra texto={texto} />}</span>
    </>
  );
}
