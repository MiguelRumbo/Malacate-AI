import type { Conexion, Contenedor, EstadoExtension, Filas, OrdenDocker, Tabla } from "../contratos";
import type { Puente } from "../puente";

type Suyo = { [K in keyof Puente as K extends `docker${string}` | `bases${string}` | "extensiones" | "ponerExtension" ? K : never]: Puente[K] };

const MARCHA: Partial<Record<OrdenDocker, Contenedor["marcha"]>> = { Encender: "Corriendo", Reiniciar: "Corriendo", Seguir: "Corriendo", Detener: "Detenido", Pausar: "Pausado" };

/** Sin Docker ni bases: contenedores, tablas y filas inventadas. */
export function extensionesSimuladas(encendidas: boolean): Suyo {
  let estado: EstadoExtension[] = [
    { cual: "Docker", encendida: encendidas },
    { cual: "Bases", encendida: encendidas },
  ];
  const uno = (i: number, nombre: string, imagen: string, marcha: Contenedor["marcha"], grupo: string | null): Contenedor => ({
    id: String(i).repeat(12),
    nombre,
    imagen,
    marcha,
    detalle: marcha === "Corriendo" ? "Up 3 hours" : "Exited (0) 2 days ago",
    puertos: marcha === "Corriendo" ? `127.0.0.1:${5430 + i}->5432/tcp` : "",
    grupo,
    ia: i === 1 ? "Leer" : "Nada",
  });
  let contenedores = [
    uno(1, "tienda-base-1", "postgres:17", "Corriendo", "tienda"),
    uno(2, "tienda-correo-1", "axllent/mailpit", "Corriendo", "tienda"),
    uno(3, "pruebas-redis", "redis:8", "Detenido", null),
  ];
  let conexiones: Conexion[] = [
    {
      id: 1,
      ficha: { nombre: "Tienda de prueba", donde: { tipo: "Servidor", dato: { clase: "Postgres", servidor: "localhost", puerto: 5432, base: "tienda", usuario: "ana", cifrado: "Ninguno" } }, solo_lectura: true },
      ia: "Nada",
      abierta: true,
    },
  ];
  const tablas: Tabla[] = [
    { esquema: "public", nombre: "clientes", vista: false, columnas: [{ nombre: "id", tipo: "bigint" }, { nombre: "nombre", tipo: "text" }] },
    { esquema: "public", nombre: "pedidos", vista: false, columnas: [{ nombre: "id", tipo: "bigint" }, { nombre: "cliente", tipo: "bigint" }, { nombre: "total", tipo: "numeric" }, { nombre: "nota", tipo: "text" }] },
  ];
  const filas: Filas = { columnas: ["id", "cliente", "total", "nota"], filas: Array.from({ length: 12 }, (_, i) => [String(i + 1), String((i % 4) + 1), `${120 + i * 35}.00`, i % 3 ? null : "Entregar por la tarde"]), cortado: false, cambiadas: null, tardo: 4 };
  const cambiar = (id: number, con: Partial<Conexion>) => void (conexiones = conexiones.map((c) => (c.id === id ? { ...c, ...con } : c)));
  return {
    extensiones: async () => estado,
    ponerExtension: async (cual, encendida) => void (estado = estado.map((e) => (e.cual === cual ? { cual, encendida } : e))),
    dockerEstado: async () => ({ tipo: "Listo", dato: { version: "29.1.0", contexto: "default", remoto: null } }),
    dockerContenedores: async () => contenedores,
    dockerMedidas: async () => contenedores.filter((c) => c.marcha === "Corriendo").map((c) => ({ id: c.id, cpu: "0.35%", memoria: "48MiB / 15.6GiB" })),
    async dockerMover(id, orden) {
      contenedores = orden === "Quitar" ? contenedores.filter((c) => c.id !== id) : contenedores.map((c) => (c.id === id ? { ...c, marcha: MARCHA[orden] ?? c.marcha } : c));
    },
    dockerRegistros: async () => "LOG:  starting PostgreSQL 17\nLOG:  database system is ready to accept connections\n",
    dockerCorrer: async (_, orden) => ({ codigo: 0, texto: `(inventado) ${orden}\n` }),
    dockerImagenes: async () => [
      { id: "a".repeat(12), nombre: "postgres:17", tamano: "438MB", creada: "2 weeks ago" },
      { id: "b".repeat(12), nombre: null, tamano: "1.1GB", creada: "3 months ago" },
    ],
    dockerQuitarImagen: async () => Promise.reject({ tipo: "EnUso" }),
    dockerPrestar: async (id, ia) => void (contenedores = contenedores.map((c) => (c.id === id ? { ...c, ia } : c))),
    basesConexiones: async () => conexiones,
    async basesGuardar(id, ficha) {
      if (id !== null) {
        cambiar(id, { ficha });
        return id;
      }
      const nueva = Math.max(0, ...conexiones.map((c) => c.id)) + 1;
      conexiones = [...conexiones, { id: nueva, ficha, ia: "Nada", abierta: false }];
      return nueva;
    },
    basesQuitar: async (id) => void (conexiones = conexiones.filter((c) => c.id !== id)),
    basesPrestar: async (id, ia) => cambiar(id, { ia }),
    basesAbrir: async (id) => cambiar(id, { abierta: true }),
    basesCerrar: async (id) => cambiar(id, { abierta: false }),
    basesEstructura: async () => tablas,
    basesColumnas: async (_, tabla) => tablas.find((x) => x.nombre === tabla)?.columnas ?? [],
    async basesConsultar(id, texto, confirmada) {
      if (/^\s*select/i.test(texto)) return filas;
      if (conexiones.find((c) => c.id === id)?.ficha.solo_lectura) throw { tipo: "SoloLectura" };
      if (!confirmada) throw { tipo: "PideConfirmar" };
      return { columnas: [], filas: [], cortado: false, cambiadas: 1, tardo: 3 };
    },
    basesDetener: async () => {},
    basesPerfiles: async () => ["default", "pruebas"],
    basesElegirArchivo: async () => "/home/ana/tienda.sqlite",
  };
}
