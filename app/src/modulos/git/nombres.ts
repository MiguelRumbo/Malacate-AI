import type { Copia, Hilo } from "../../contratos";
import { visible } from "../../ui/BloqueGrana";

export const esPrincipal = (h: Hilo) => h.copia === null && h.padre === null;

export const nombreCopia = ({ carpeta, rama }: { carpeta: string; rama?: string | null }) => rama ?? carpeta.split(/[\\/]/).at(-1)!;

export const nombreHilo = (h: Hilo) => visible(h.titulo ?? nombreCopia({ carpeta: h.copia ?? "" }));

/** Trabajo que se perdería o se olvidaría: archivos sin guardar o commits que el proyecto no tiene. */
export const aMedias = ({ estado }: Copia) => estado.tipo === "Sana" && (estado.dato.cambios > 0 || !!estado.dato.adelante);
