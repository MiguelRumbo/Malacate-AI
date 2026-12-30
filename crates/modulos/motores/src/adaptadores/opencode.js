// Lo pone Malacate en cada turno. OpenCode no pregunta por todo lo que hace: con esto consulta antes de cada acción, y sin
// esto no existe el modo que Malacate le pide, así que no trabaja.
import { spawn } from "node:child_process"

const DE = JSON.parse(DATOS)

const decir = (que) => process.stderr.write(DE.marca + JSON.stringify(que) + "\n")

const consultar = (accion) =>
  new Promise((si, no) => {
    const hijo = spawn(DE.filtro.programa, DE.filtro.argumentos, { stdio: ["pipe", "ignore", "pipe"], windowsHide: true })
    let motivo = ""
    hijo.stderr.on("data", (d) => (motivo += d))
    hijo.on("error", () => no(new Error(DE.sin_revisar)))
    hijo.on("close", (codigo) =>
      codigo === 0 ? si() : no(new Error((codigo === 2 && motivo.trim()) || DE.sin_revisar)),
    )
    hijo.stdin.on("error", () => {})
    hijo.stdin.end(JSON.stringify(accion))
  })

export const Malacate = async ({ directory }) => ({
  config: async (c) => {
    const con = (a, reglas) => ({ ...a, permission: reglas })
    c.permission = DE.reglas
    c.agent = {
      ...c.agent,
      malacate: { mode: "primary", description: "Malacate", permission: DE.reglas },
      plan: con(c.agent?.plan, DE.de_plan),
      // Solo ponía título a la conversación, con otra llamada al modelo.
      title: { disable: true },
    }
    // Lo que un subagente pregunte no llega a nadie: se queda esperando.
    for (const nombre of Object.keys({ general: 0, explore: 0, ...c.agent }))
      if (!["malacate", "plan", "title"].includes(nombre))
        c.agent[nombre] = con(c.agent[nombre], nombre === "explore" ? DE.de_plan : DE.reglas)
  },
  event: async ({ event: { type, properties: p } }) => {
    if (type === "session.status" && p.status?.type === "retry") decir({ fallo: p.status.message })
    const m = type === "message.updated" ? p.info : undefined
    if (m?.role === "assistant" && m.time?.completed)
      decir({ gasto: { id: m.id, modelo: `${m.providerID}/${m.modelID}`, ...m.tokens } })
  },
  "tool.execute.before": async ({ tool }, salida) => {
    if (DE.filtro) await consultar({ cwd: directory, tool, args: salida.args })
    // OpenCode no pregunta por un comando sin programa, como el que solo vacía un archivo. Así siempre lleva uno.
    if (DE.antes && tool === "bash" && !salida.args.command.startsWith(DE.antes)) salida.args.command = DE.antes + salida.args.command
  },
})
