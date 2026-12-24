// El único archivo que habla con Tauri.
import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Aviso, Contenido, EnCola, Envio, Estado, Evento, Hilo, Ia, Modelo, Modo, Proyecto, Solicitud } from "./contratos";
import { textos } from "./textos/es";

export type Motor = { ia: Ia; version: string | null; problema: string | null; modelos: Modelo[]; modos: Modo[] };

export interface Puente {
  proyectos(): Promise<Proyecto[]>;
  elegirCarpeta(): Promise<string | null>;
  /** La carpeta es la última que devolvió `elegirCarpeta`. */
  registrarProyecto(nombre: string, ia: Ia): Promise<Proyecto>;
  motores(): Promise<Motor[]>;
  hiloPrincipal(proyecto: number): Promise<Hilo>;
  /** Los últimos `cuantos` eventos anteriores a `antesDe`, del más viejo al más nuevo. */
  historia(hilo: number, antesDe: number | null, cuantos: number): Promise<Evento[]>;
  cola(hilo: number): Promise<EnCola[]>;
  enviar(hilo: number, envio: Envio): Promise<EnCola>;
  retirar(mensaje: number): Promise<void>;
  detener(hilo: number): Promise<void>;
  continuar(hilo: number): Promise<void>;
  permisosPendientes(): Promise<Solicitud[]>;
  resolverPermiso(id: number, permitir: boolean): Promise<void>;
  /** Devuelve la función que deja de escuchar. */
  escuchar(cb: (aviso: Aviso) => void): () => void;
}

// Nada se pide hasta que la ventana escucha: un aviso entre medias se perdería.
let escuchando: Promise<unknown> = Promise.resolve();
const pedir = <T>(comando: string, datos?: Record<string, unknown>) => escuchando.then(() => invoke<T>(comando, datos));

export const puenteTauri: Puente = {
  proyectos: () => pedir("proyectos"),
  elegirCarpeta: () => pedir("elegir_carpeta"),
  registrarProyecto: (nombre, ia) => pedir("registrar_proyecto", { nombre, ia }),
  motores: () => pedir("motores"),
  hiloPrincipal: (proyecto) => pedir("hilo_principal", { proyecto }),
  historia: (hilo, antesDe, cuantos) => pedir("historia", { hilo, antesDe, cuantos }),
  cola: (hilo) => pedir("cola", { hilo }),
  enviar: (hilo, envio) => pedir("enviar", { hilo, envio }),
  retirar: (mensaje) => pedir("retirar", { mensaje }),
  detener: (hilo) => pedir("detener", { hilo }),
  continuar: (hilo) => pedir("continuar", { hilo }),
  permisosPendientes: () => pedir("permisos_pendientes"),
  resolverPermiso: (id, permitir) => pedir("resolver_permiso", { id, permitir }),
  escuchar(cb) {
    const dejar = listen<Aviso>("aviso", (e) => cb(e.payload));
    escuchando = Promise.all([escuchando, dejar]);
    escuchando.catch(() => {}); // Lo cuenta la primera petición.
    return () => void dejar.then((f) => f(), () => {});
  },
};

/** Dentro de la ventana, Tauri; en un navegador, datos inventados. `escena` solo cambia estos. */
export function puenteDelEntorno(escena: string | null): Puente {
  return isTauri() ? puenteTauri : crearPuenteSimulado(escena);
}

/** Datos inventados en memoria, para ver la app en un navegador sin Tauri. */
export function crearPuenteSimulado(escena: string | null = null): Puente {
  const t = textos.simulado;
  const oyentes = new Set<(aviso: Aviso) => void>();
  const avisar = (aviso: Aviso) => oyentes.forEach((cb) => cb(aviso));
  const proyectos: Proyecto[] = (escena === "vacio" ? [] : t.proyectos).map((nombre, i) => ({
    id: i + 1,
    nombre,
    carpeta: `${t.carpeta}-${i + 1}`,
    reglas: { ias: [i ? "Codex" : "Claude"], modo: "Auto" },
  }));
  const hilos = new Map<number, Hilo>();
  const eventos = new Map<number, Evento[]>();
  const colas = new Map<number, EnCola[]>();
  const relojes = new Map<number, ReturnType<typeof setTimeout>>();
  let carpeta: string | null = null;
  let numero = 0;
  let turno = 0;
  let pendientes: Solicitud[] = [
    { id: 1, hilo: 1, accion: { tipo: "Ejecutar", dato: { comando: t.comando, carpeta: null } }, motivo: t.motivoPermiso, creada: Date.now() },
  ];

  const hiloDe = (id: number) => {
    const hilo = hilos.get(id);
    if (!hilo) throw { tipo: "NoExiste" };
    return hilo;
  };
  const anotar = (hilo: number, contenido: Contenido) => {
    if (contenido.tipo === "Mensaje") turno++;
    const evento: Evento = { numero: ++numero, turno, cuando: Date.now(), contenido };
    eventos.set(hilo, [...(eventos.get(hilo) ?? []), evento]);
    avisar({ tipo: "HiloEvento", dato: { hilo, evento } });
  };
  const estado = (id: number, estado: Estado) => {
    hiloDe(id).estado = estado;
    avisar({ tipo: "HiloEstado", dato: { hilo: id, estado } });
  };
  const trabajar = (hilo: number, texto: string) => {
    estado(hilo, { tipo: "Trabajando" });
    const ia = proyectos.find((p) => p.id === hilo)?.reglas.ias[0] ?? "Claude";
    anotar(hilo, { tipo: "Inicio", dato: { ia, modelo: null, esfuerzo: null, modo: "Auto" } });
    relojes.set(
      hilo,
      setTimeout(() => {
        relojes.delete(hilo);
        anotar(hilo, { tipo: "Texto", dato: t.contesta(texto) });
        anotar(hilo, { tipo: "Fin" });
        estado(hilo, { tipo: "Listo" });
        const sigue = colas.get(hilo)?.shift();
        if (sigue) {
          avisar({ tipo: "HiloCola", dato: { hilo } });
          anotar(hilo, { tipo: "Mensaje", dato: sigue.envio.texto });
          trabajar(hilo, sigue.envio.texto);
        }
      }, 800),
    );
  };

  // El primer proyecto ya trae conversación.
  hilos.set(1, { id: 1, proyecto: 1, estado: { tipo: "Listo" } });
  anotar(1, { tipo: "Mensaje", dato: t.pedido });
  anotar(1, { tipo: "Inicio", dato: { ia: "Claude", modelo: null, esfuerzo: null, modo: "Auto" } });
  anotar(1, { tipo: "Texto", dato: t.respuesta });
  anotar(1, { tipo: "AccionInicia", dato: { id: "a1", que: t.accion } });
  anotar(1, { tipo: "AccionTermina", dato: { id: "a1", bien: false, salida: t.salida } });
  anotar(1, { tipo: "Fin" });
  if (escena === "permiso") {
    hiloDe(1).estado = { tipo: "EsperaPermiso" };
    anotar(1, { tipo: "Permiso", dato: pendientes[0]! });
  }

  return {
    proyectos: async () => structuredClone(proyectos),
    elegirCarpeta: async () => (carpeta = `${t.carpeta}-${proyectos.length + 1}`),
    async registrarProyecto(nombre, ia) {
      if (!nombre.trim()) throw { tipo: "NombreVacio" };
      if (!carpeta) throw { tipo: "CarpetaInvalida", dato: "" };
      const proyecto: Proyecto = { id: proyectos.length + 1, nombre, carpeta, reglas: { ias: [ia], modo: "Auto" } };
      carpeta = null;
      proyectos.push(proyecto);
      avisar({ tipo: "Proyecto", dato: proyecto });
      return proyecto;
    },
    motores: async () => [
      { ia: "Claude", version: "1.0", problema: null, modelos: [{ id: "opus", nombre: "Opus", esfuerzos: ["low", "medium", "high"] }], modos: ["Plan", "Preguntar", "Auto"] },
      { ia: "Codex", version: "1.0", problema: null, modelos: [{ id: "gpt", nombre: "GPT", esfuerzos: ["low", "medium", "high"] }], modos: ["Plan", "Preguntar", "Auto"] },
      { ia: "Antigravity", version: null, problema: t.sinCli, modelos: [], modos: [] },
    ],
    async hiloPrincipal(proyecto) {
      // En el simulado el hilo principal lleva el número de su proyecto.
      if (!hilos.has(proyecto)) hilos.set(proyecto, { id: proyecto, proyecto, estado: { tipo: "Listo" } });
      return { ...hiloDe(proyecto) };
    },
    historia: async (hilo, antesDe, cuantos) =>
      (eventos.get(hilo) ?? []).filter((e) => antesDe === null || e.numero < antesDe).slice(-cuantos),
    cola: async (hilo) => [...(colas.get(hilo) ?? [])],
    async enviar(hilo, envio) {
      if (!envio.texto.trim()) throw { tipo: "TextoVacio" };
      const enCola = { id: ++numero, envio };
      if (hiloDe(hilo).estado.tipo === "Trabajando") {
        colas.set(hilo, [...(colas.get(hilo) ?? []), enCola]);
        avisar({ tipo: "HiloCola", dato: { hilo } });
      } else {
        anotar(hilo, { tipo: "Mensaje", dato: envio.texto });
        trabajar(hilo, envio.texto);
      }
      return enCola;
    },
    async retirar(mensaje) {
      for (const [hilo, cola] of colas) {
        if (!cola.some((m) => m.id === mensaje)) continue;
        colas.set(hilo, cola.filter((m) => m.id !== mensaje));
        avisar({ tipo: "HiloCola", dato: { hilo } });
        return;
      }
      throw { tipo: "YaEnviado" };
    },
    async detener(hilo) {
      if (!relojes.has(hilo)) throw { tipo: "SinTurno" };
      clearTimeout(relojes.get(hilo));
      relojes.delete(hilo);
      anotar(hilo, { tipo: "Interrumpido", dato: { tipo: "Detenido" } });
      estado(hilo, { tipo: "Interrumpido", dato: { tipo: "Detenido" } });
    },
    async continuar(hilo) {
      if (hiloDe(hilo).estado.tipo !== "Interrumpido") throw { tipo: "NadaQueContinuar" };
      trabajar(hilo, t.continuar);
    },
    permisosPendientes: async () => [...pendientes],
    async resolverPermiso(id, permitir) {
      if (!pendientes.some((s) => s.id === id)) throw { tipo: "YaResuelta" };
      pendientes = pendientes.filter((s) => s.id !== id);
      avisar({ tipo: "PermisoResuelto", dato: { id, respuesta: permitir ? "Permitida" : "Negada" } });
    },
    escuchar(cb) {
      oyentes.add(cb);
      return () => void oyentes.delete(cb);
    },
  };
}
