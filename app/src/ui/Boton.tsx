import type { ComponentProps } from "react";
import "./Boton.css";

type Props = ComponentProps<"button"> & { variante?: "principal" | "secundario" | "grana" };

export function Boton({ variante = "secundario", className = "", type = "button", ...resto }: Props) {
  return <button type={type} className={`boton boton-${variante} ${className}`} {...resto} />;
}
