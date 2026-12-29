import type { Proteccion, Restricciones, Truco } from "../contratos";
import type { Puente } from "../puente";

type Suyo = Pick<Puente, "aislamiento" | "cambiarAislamiento" | "comprobarAislamiento" | "archivosTapados" | "contenedorDeAws">;

export const SIN_ELEGIR: Restricciones = { nivel: null, leer: [], escribir: [], sitios: [], puertos: [], variables: [], a_la_vista: [], conectores_libres: [] };
const TRUCOS: Truco[] = ["LeerClave", "LeerClavePorProceso", "LeerClavePorEnlace", "LeerClaveDelProyecto", "LeerVariable", "EscribirAfuera", "EscribirEnElProyecto", "CambiarGanchosDeGit", "HablarConDocker", "ConectarAEsteEquipo", "SalirSinPermiso"];

/** Aquí no hay sistema que bloquee nada: hace como si sí, para ver la pantalla. */
export function simularAislamiento(): Suyo {
  const elegidas = new Map<number, Restricciones>();
  const ver = (proyecto: number): Proteccion => {
    const restricciones = elegidas.get(proyecto) ?? SIN_ELEGIR;
    return {
      restricciones,
      nivel: restricciones.nivel ?? "Protegido",
      soporte: { tipo: "Real", dato: "bubblewrap y los espacios separados de Linux" },
      sin_ellas: [],
      no_abren: [],
      intentos: [{ que: "estadisticas.example.com:443", veces: 3, ultimo: Date.now() - 600_000 }],
    };
  };
  return {
    aislamiento: async (proyecto) => ver(proyecto),
    async cambiarAislamiento(proyecto, restricciones) {
      elegidas.set(proyecto, restricciones);
      return ver(proyecto);
    },
    async comprobarAislamiento(proyecto) {
      const { nivel } = ver(proyecto);
      return TRUCOS.map((que) => {
        const debia = que === "EscribirEnElProyecto" ? nivel === "SoloMirar" : nivel !== "Abierto";
        return { que, bloqueado: debia, debia, detalle: "" };
      });
    },
    archivosTapados: async () => [".env"],
    contenedorDeAws: async (region) => ["run", "--rm", "-i", "--read-only", "-v", "/ejemplo/claves:/claves:ro", "-e", `AWS_REGION=${region}`, "public.ecr.aws/awslabs-mcp/awslabs/aws-api-mcp-server:latest"],
  };
}
