import type { Hilo, MotivoPull, NuevoPull, Pull, PullDetalle, Salida } from "../contratos";
import type { Puente } from "../puente";
import { textos } from "../textos/es";

const HORA = 3_600_000;

type DeGitHub = { [K in keyof Puente as K extends `github${string}` ? K : never]: Puente[K] };

/** Un GitHub inventado, para ver esa parte en un navegador. */
export function githubSimulado(hilos: Map<number, Hilo>): DeGitHub {
  const t = textos.simulado.github;
  const ana = "ana-ejemplo";
  const laura = "laura-ejemplo";
  const repo = { nombre: "ejemplo/tienda-ceiba", publico: false, principal: "main", puede_publicar: true };
  const pull = (numero: number, titulo: string, rama: string, motivos: MotivoPull[], horas: number): Pull => ({
    numero,
    titulo,
    autor: ana,
    rama,
    commit: `c${numero}`,
    base: "main",
    estado: "Abierto",
    ajeno: false,
    movido: Date.now() - horas * HORA,
    veredicto: { listo: motivos.every((m) => m.tipo === "Omitidas" || m.tipo === "SinComprobaciones"), motivos },
  });
  const detalle = (p: Pull, cuerpo: string, mas: Partial<PullDetalle> = {}): PullDetalle => ({
    pull: p,
    cuerpo,
    comprobaciones: t.checks.map((nombre) => ({ nombre, grupo: null, estado: "Paso" })),
    comentarios: [],
    archivos: [{ ruta: t.archivo, mas: 48, menos: 6 }],
    revisores: [],
    ...mas,
  });
  const [correo, envios, carrito] = t.pulls;
  const pulls: PullDetalle[] = [
    detalle(pull(42, correo!.titulo, "hilo/correo", [{ tipo: "FaltaRevision" }], 3), correo!.cuerpo, {
      revisores: [laura],
      comentarios: [
        { autor: laura, texto: t.pregunta, cuando: Date.now() - 2 * HORA, clase: { tipo: "Comentario" } },
        { autor: laura, texto: t.enLinea, cuando: Date.now() - HORA, clase: { tipo: "EnLinea", dato: { ruta: t.archivo, linea: 18 } } },
      ],
    }),
    detalle(pull(41, envios!.titulo, "envios", [{ tipo: "Fallo", dato: [t.checks[0]!] }], 26), envios!.cuerpo, {
      comprobaciones: t.checks.map((nombre, i) => ({ nombre, grupo: null, estado: i ? "Paso" : "Fallo" })),
    }),
    detalle({ ...pull(39, carrito!.titulo, "carrito", [], 120), estado: "Unido" }, carrito!.cuerpo),
  ];
  const issues = t.issues.map((titulo, i) => ({ numero: 37 - i * 2, titulo, autor: laura, movido: Date.now() - (i + 1) * 20 * HORA }));
  const guardados = new Set<number>();
  const busca = (numero: number) => {
    const uno = pulls.find((p) => p.pull.numero === numero);
    if (!uno) throw { tipo: "NoExiste" };
    return uno;
  };
  const salida = async (hilo: number): Promise<Salida> => {
    const h = hilos.get(hilo);
    if (!h?.copia) throw { tipo: "RamaPrincipal" };
    const rama = `hilo/${h.copia.split("/").at(-1)}`;
    const listo = guardados.has(hilo);
    return {
      repositorio: repo,
      rama,
      commit: `h${hilo}`,
      titulos: listo ? [h.titulo ?? rama] : [],
      total: listo ? 1 : 0,
      sin_guardar: listo ? 0 : 2,
      cambios: { archivos: [t.archivo, t.clave].map((ruta) => ({ ruta, antes: null, clase: "Nuevo", mas: 12, menos: 0 })), total: 2 },
      con_secretos: [t.clave],
      pull: pulls.find((p) => p.pull.rama === rama && p.pull.estado === "Abierto")?.pull.numero ?? null,
    };
  };
  return {
    githubRepositorio: async () => repo,
    githubPulls: async () => pulls.map((p) => structuredClone(p.pull)),
    githubPull: async (_proyecto, _repositorio, numero) => structuredClone(busca(numero)),
    githubIssues: async () => structuredClone(issues),
    async githubIssue(_proyecto, _repositorio, numero) {
      const issue = issues.find((i) => i.numero === numero);
      if (!issue) throw { tipo: "NoExiste" };
      return { issue, cuerpo: t.issue, comentarios: [] };
    },
    githubSalida: salida,
    async githubGuardar(hilo, titulo) {
      if (!titulo.trim()) throw { tipo: "TextoVacio" };
      guardados.add(hilo);
    },
    async githubPublicar(hilo, commit, nuevo: NuevoPull | null) {
      const sale = await salida(hilo);
      if (sale.sin_guardar) throw { tipo: "SinGuardar" };
      if (sale.commit !== commit) throw { tipo: "Cambio" };
      if (sale.pull !== null || !nuevo) return sale.pull;
      const numero = 40 + pulls.length;
      pulls.unshift(detalle(pull(numero, nuevo.titulo, sale.rama, [{ tipo: nuevo.borrador ? "Borrador" : "SinComprobaciones" }], 0), nuevo.cuerpo, { comprobaciones: [] }));
      return numero;
    },
    async githubComentar(_proyecto, _repositorio, numero, texto) {
      if (!texto.trim()) throw { tipo: "TextoVacio" };
      pulls.find((p) => p.pull.numero === numero)?.comentarios.push({ autor: ana, texto: texto.trim(), cuando: Date.now(), clase: { tipo: "Comentario" } });
    },
    githubPedirRevision: async (_proyecto, _repositorio, numero, quien) => void busca(numero).revisores.push(quien.trim().replace(/^@/, "")),
    async githubUnir(_proyecto, _repositorio, numero, commit) {
      const { pull } = busca(numero);
      if (pull.commit !== commit) throw { tipo: "Cambio" };
      pull.estado = "Unido";
    },
    githubAbrir: async () => {},
  };
}
