import { explicar, textos } from "../../textos/es";

const t = textos.docker;

export function explicarDocker(error: unknown): string {
  const { tipo = "", dato } = (error ?? {}) as { tipo?: string; dato?: unknown };
  if (tipo === "Fallo") return t.fallo(String(dato));
  return t.errores[tipo] ?? explicar(error);
}
