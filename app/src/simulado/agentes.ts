import type { Agente, Ficha, Figura, Modo, Tarea } from "../contratos";
import type { Puente } from "../puente";
import { textos } from "../textos/es";

/** Agentes en memoria, para ver la app sin su motor. */
export function agentesSimulados(): Pick<Puente, "agentes" | "crearAgente" | "cambiarAgente" | "encenderAgente" | "quitarAgente"> {
  let ultimo = 0;
  const lista: Agente[] = [];
  const estrenados = new Set<number>();
  const sumar = (proyecto: number, ficha: Ficha) => {
    const nuevo = { id: ++ultimo, proyecto, ficha: { ...ficha }, encendido: true };
    lista.push(nuevo);
    return nuevo;
  };
  const suyo = (id: number) => {
    const agente = lista.find((a) => a.id === id);
    if (!agente) throw { tipo: "NoExiste" };
    return agente;
  };
  const libre = (proyecto: number, { nombre }: Ficha, id?: number) => {
    if (lista.some((a) => a.proyecto === proyecto && a.id !== id && a.ficha.nombre.toLowerCase() === nombre.trim().toLowerCase())) throw { tipo: "YaEsta" };
  };
  return {
    async agentes(proyecto) {
      if (!estrenados.has(proyecto)) {
        estrenados.add(proyecto);
        for (const [nombre, figura, tarea, modo, instrucciones] of textos.simulado.agentes)
          sumar(proyecto, { nombre: nombre!, figura: figura as Figura, tarea: tarea as Tarea, modo: modo as Modo, instrucciones: instrucciones!, ia: null });
      }
      return structuredClone(lista.filter((a) => a.proyecto === proyecto));
    },
    async crearAgente(proyecto, ficha) {
      libre(proyecto, ficha);
      return structuredClone(sumar(proyecto, ficha));
    },
    async cambiarAgente(id, ficha) {
      libre(suyo(id).proyecto, ficha, id);
      suyo(id).ficha = { ...ficha };
      return structuredClone(suyo(id));
    },
    async encenderAgente(id, encendido) {
      suyo(id).encendido = encendido;
      return structuredClone(suyo(id));
    },
    async quitarAgente(id) {
      lista.splice(lista.indexOf(suyo(id)), 1);
    },
  };
}
