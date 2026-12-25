import type { Cifrado, ClaseServidor, DondeBase, Tabla } from "../../contratos";

export type Clase = ClaseServidor | "Archivo" | "Dynamo";

export const claseDe = (donde: DondeBase): Clase => (donde.tipo === "Servidor" ? donde.dato.clase : donde.tipo);

export const PUERTOS: Record<ClaseServidor, number> = { Postgres: 5432, MySql: 3306 };

export const deEsteEquipo = (servidor: string) => /^(localhost|127\.0\.0\.1|::1)$/i.test(servidor.trim());

/** Lo que suele funcionar: una base de este equipo casi nunca trae un certificado que se pueda comprobar. */
export function cifradoUsual(clase: ClaseServidor, servidor: string): Cifrado {
  if (!deEsteEquipo(servidor)) return "Comprobado";
  return clase === "MySql" ? "SinComprobar" : "Ninguno";
}

/** Una consulta para mirar esa tabla, con sus nombres entre las comillas de cada base. */
export function mirar(clase: Clase, { esquema, nombre }: Tabla): string {
  const comilla = clase === "MySql" ? "`" : '"';
  const citar = (x: string) => comilla + x.replaceAll(comilla, comilla + comilla) + comilla;
  if (clase === "Dynamo") return `SELECT * FROM ${citar(nombre)}`;
  return `SELECT * FROM ${esquema && clase !== "Archivo" ? `${citar(esquema)}.` : ""}${citar(nombre)} LIMIT 100`;
}
