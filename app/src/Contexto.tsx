import { Blocks, BookOpen, Bot, ChevronRight, FileText, Folder, FolderInput, Gavel, Globe, MessageSquare, NotebookPen, Pin, Plus, ScrollText, Search, ShieldCheck, type LucideIcon } from "lucide-react";
import { useState } from "react";
import type { Ensayo, Ia, Proyecto, Recuerdo } from "./contratos";
import type { Puente } from "./puente";
import { DetalleArchivo, NuevosArchivos, queEs, useArchivos } from "./modulos/contexto/Archivos";
import { deQuien, DetalleDecision, NuevaDecision, useDecisiones } from "./modulos/contexto/Decisiones";
import { Propuestos } from "./modulos/contexto/Propuestos";
import { DetalleRegla, Lecturas, PreguntaDeArchivos, queRegla, QuienManda, tituloDe, useAcciones } from "./modulos/instrucciones/ArchivosDeIa";
import type { ArchivosLeidos } from "./modulos/instrucciones/useArchivosDeIa";
import { consejosDe, DetalleConsejo, ParaCadaIa } from "./modulos/reparto/Consejos";
import { textos } from "./textos/es";
import { visible } from "./ui/BloqueGrana";
import { Boton } from "./ui/Boton";
import { Mas } from "./ui/Mas";
import { Pantalla, type Marco } from "./ui/Pantalla";
import { Tarjeta } from "./ui/Tarjeta";
import "./Contexto.css";

const t = textos.contextoDelProyecto;
const ICONOS = { Archivo: FileText, Carpeta: FolderInput, Enlace: Globe };
const DE_REGLA = { Instruccion: BookOpen, Bloqueo: ShieldCheck, Permiso: ShieldCheck, Agente: Bot };
const plano = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

type Grupo = "decisiones" | "archivos" | "reglas";
type Fila = { clave: string; grupo: Grupo; icono: LucideIcon; nombre: string; que: string; fijado?: boolean; apagada?: boolean };
type Viendo = { que: "fila"; clave: string } | { que: "decision" | "manda" | "lecturas" | "Archivo" | "Carpeta" | "Enlace"; vez: number };

type Props = {
  puente: Puente;
  marco: Marco;
  proyecto: Proyecto;
  alGuardado: (proyecto: Proyecto) => void;
  /** Lo que las IAs proponen recordar. */
  recuerdos: Recuerdo[];
  releer: () => Promise<void>;
  nombreDe: (hilo: number) => string | null;
  /** `null`: comparar está apagado. */
  alEnsayar: ((ensayo: Ensayo) => void) | null;
  alVerComparacion: (id: number) => void;
  /** Lo que dicen los archivos del proyecto. */
  leido: ArchivosLeidos;
  /** Las que pueden interpretarlos ahora. */
  ias: Ia[];
  ahora: number;
  alCambiarAgentes: () => void;
};

/** Todo lo que recibe cualquier IA del proyecto, en una lista. Se usa con `key` del proyecto. */
export function Contexto({ puente, marco, proyecto, alGuardado, recuerdos, releer, nombreDe, alEnsayar, alVerComparacion, leido, ias, ahora, alCambiarAgentes }: Props) {
  const decisiones = useDecisiones(puente, proyecto.id);
  const adjuntos = useArchivos(puente, proyecto.id);
  const acciones = useAcciones(puente, proyecto, leido, alCambiarAgentes);
  const [grupo, setGrupo] = useState<Grupo | "todo">("todo");
  const [busca, setBusca] = useState<string | null>(null);
  const [viendo, setViendo] = useState<Viendo | null>(null);

  const consejos = consejosDe(proyecto);
  const propuestas = leido.datos?.propuestas ?? [];
  const filas: Fila[] = [
    ...(decisiones.lista ?? []).map((d): Fila => ({ clave: `d${d.id}`, grupo: "decisiones", icono: MessageSquare, nombre: visible(d.texto), que: deQuien(d) })),
    ...consejos.map((c): Fila => ({ clave: `c${c.id}`, grupo: "decisiones", icono: MessageSquare, nombre: visible(c.texto), que: textos.consejos.titulo, apagada: !c.encendida })),
    ...(proyecto.reglas.manual ? [{ clave: "manual", grupo: "decisiones", icono: NotebookPen, nombre: visible(proyecto.reglas.manual), que: textos.consejos.nota } as Fila] : []),
    ...(adjuntos.lista ?? []).map((a): Fila => ({ clave: `a${a.id}`, grupo: "archivos", icono: ICONOS[a.origen.tipo], nombre: visible(a.nombre), que: queEs(a), fijado: a.fijado })),
    ...propuestas.map((p): Fila => ({ clave: `r${p.id}`, grupo: "reglas", icono: DE_REGLA[p.que.tipo], nombre: tituloDe(p), que: queRegla(p), apagada: !p.encendida })),
  ];
  const cuantas = (g: Grupo) => filas.filter((f) => f.grupo === g).length;
  const buscado = plano(busca?.trim() ?? "");
  const vistas = filas.filter((f) => (grupo === "todo" || f.grupo === grupo) && plano(`${f.nombre} ${f.que}`).includes(buscado));
  // Encender en bloque solo lo que es texto: los permisos y los agentes se miran uno por uno.
  const porEncender = propuestas.filter((p) => !p.encendida && !p.vieja && (p.que.tipo === "Instruccion" || p.que.tipo === "Bloqueo"));
  const fila = viendo?.que === "fila" ? filas.find((f) => f.clave === viendo.clave) : undefined;
  const elegida = fila ?? (viendo === null || viendo.que === "fila" ? vistas[0] : undefined);
  const abrir = (que: Exclude<Viendo["que"], "fila">) => setViendo((v) => ({ que, vez: (v && "vez" in v ? v.vez : 0) + 1 }));
  const verFila = (clave: string | null) => setViendo(clave === null ? null : { que: "fila", clave });
  const error = decisiones.error ?? adjuntos.error ?? leido.error;
  const conArchivos = !!leido.datos?.archivos.length;

  function detalle() {
    if (viendo && viendo.que !== "fila") {
      if (viendo.que === "decision") return <NuevaDecision puente={puente} proyecto={proyecto.id} decisiones={decisiones} alEnsayar={alEnsayar} alCerrar={(d) => verFila(d && `d${d.id}`)} />;
      if (viendo.que === "manda") return <QuienManda proyecto={proyecto} leido={leido} acciones={acciones} alCerrar={() => verFila(null)} />;
      if (viendo.que === "lecturas") return <Lecturas proyecto={proyecto} leido={leido} ahora={ahora} alCerrar={() => verFila(null)} />;
      return <NuevosArchivos key={viendo.vez} puente={puente} proyecto={proyecto.id} ias={proyecto.reglas.ias} que={viendo.que} adjuntos={adjuntos} alCerrar={(a) => verFila(a && `a${a.id}`)} />;
    }
    if (viendo?.que === "fila" && viendo.clave === "manual") return <ParaCadaIa key={proyecto.reglas.manual} {...{ puente, proyecto, alGuardado }} />;
    if (!elegida) return null;
    const { clave } = elegida;
    const id = Number(clave.slice(1));
    const decision = clave[0] === "d" && decisiones.lista?.find((d) => d.id === id);
    if (decision) return <DetalleDecision key={clave} puente={puente} decision={decision} decisiones={decisiones} alVerComparacion={alVerComparacion} />;
    const consejo = clave[0] === "c" && consejos.find((c) => c.id === id);
    if (consejo) return <DetalleConsejo key={clave} {...{ puente, proyecto, alGuardado, consejo }} />;
    const adjunto = clave[0] === "a" && adjuntos.lista?.find((a) => a.id === id);
    if (adjunto) return <DetalleArchivo key={clave} puente={puente} adjunto={adjunto} ias={proyecto.reglas.ias} adjuntos={adjuntos} />;
    const propuesta = clave[0] === "r" && propuestas.find((p) => p.id === id);
    if (propuesta) return <DetalleRegla key={clave} {...{ proyecto, leido, acciones, propuesta }} />;
    return <ParaCadaIa key={proyecto.reglas.manual} {...{ puente, proyecto, alGuardado }} />;
  }

  return (
    <Pantalla
      fija
      {...marco}
      dato={t.dato}
      detalle={t.detalle}
      acciones={
        <>
          <Mas
            grupos={[
              [
                { id: "manual", nombre: textos.consejos.paraCada, icono: NotebookPen, alElegir: () => verFila("manual") },
                conArchivos && { id: "manda", nombre: textos.instrucciones.manda, detalle: leido.datos && textos.instrucciones.mandan[leido.datos.manda].titulo, icono: Gavel, alElegir: () => abrir("manda") },
                { id: "lecturas", nombre: textos.instrucciones.titulo, detalle: textos.instrucciones.lecturas, icono: ScrollText, alElegir: () => abrir("lecturas") },
                !!leido.datos?.dijo_no && !!leido.datos.por_interpretar.length && { id: "interpretar", nombre: textos.instrucciones.siempreSi, icono: Blocks, alElegir: () => void acciones.noInterpretar(false) },
              ],
            ]}
          />
          <Mas
            variante="principal"
            rotulo={t.agregar}
            icono={<Plus size={16} aria-hidden="true" />}
            grupos={[
              [
                { id: "decision", nombre: t.nuevos.decision, icono: MessageSquare, alElegir: () => abrir("decision") },
                { id: "archivo", nombre: t.nuevos.archivo, icono: FileText, alElegir: () => abrir("Archivo") },
                { id: "carpeta", nombre: t.nuevos.carpeta, icono: Folder, alElegir: () => abrir("Carpeta") },
                { id: "enlace", nombre: t.nuevos.enlace, icono: Globe, alElegir: () => abrir("Enlace") },
              ],
            ]}
          />
        </>
      }
    >
      {error && (
        <div className="vidrio denso aviso-suelto" role="alert">
          <p>{error}</p>
          <Boton onClick={() => void Promise.all([decisiones.leer(), adjuntos.leer(), leido.releer()])}>{textos.fallo.reintentar}</Boton>
        </div>
      )}
      <div className="lado-a-lado contexto">
        <Tarjeta className="contexto-lista">
          <div className="contexto-filtros">
            {busca === null ? (
              <ul className="fichas" aria-label={t.filtro}>
                {(["todo", "decisiones", "archivos", "reglas"] as const).map(
                  (g) =>
                    (g === "todo" || cuantas(g) > 0) && (
                      <li key={g}>
                        <button type="button" className="ficha" aria-pressed={grupo === g} onClick={() => setGrupo(g)}>
                          {g === "todo" ? t.todo : t.grupos[g](cuantas(g))}
                        </button>
                      </li>
                    ),
                )}
              </ul>
            ) : (
              <input
                autoFocus
                type="search"
                className="entrada"
                aria-label={t.buscar}
                placeholder={t.buscar}
                value={busca}
                onChange={(e) => setBusca(e.target.value)}
                onKeyDown={(e) => e.key === "Escape" && setBusca(null)}
              />
            )}
            <Boton className="boton-icono boton-liso" aria-label={t.buscar} title={t.buscar} aria-pressed={busca !== null} onClick={() => setBusca(busca === null ? "" : null)}>
              <Search size={16} aria-hidden="true" />
            </Boton>
          </div>
          {!filas.length && <p>{decisiones.lista && adjuntos.lista ? t.vacio : textos.archivos.cargando}</p>}
          {filas.length > 0 && !vistas.length && <p>{t.sinCoincidencias}</p>}
          <ul className="lista contexto-filas recorre">
            {vistas.map((f) => (
              <li key={f.clave} className={f.apagada ? "apagada" : undefined}>
                <button type="button" className="renglon" aria-current={elegida?.clave === f.clave || undefined} onClick={() => verFila(f.clave)}>
                  <span className="icono">
                    <f.icono size={16} aria-hidden="true" />
                  </span>
                  <span className="renglon-texto">
                    <span>{f.nombre}</span>
                    <small>{f.apagada ? t.apagada(f.que) : f.que}</small>
                  </span>
                  {f.fijado && <Pin size={16} aria-label={textos.archivos.fijado} />}
                  <ChevronRight size={16} aria-hidden="true" />
                </button>
              </li>
            ))}
          </ul>
          {grupo === "reglas" && porEncender.length > 1 && (
            <div className="tarjeta-pie">
              <Boton aria-disabled={acciones.ocupado} onClick={() => void acciones.encender(porEncender, true)}>
                {textos.instrucciones.todas(porEncender.length)}
              </Boton>
            </div>
          )}
        </Tarjeta>
        <div className="contexto-lado">
          <Propuestos
            puente={puente}
            recuerdos={recuerdos}
            nombreDe={nombreDe}
            alEnsayar={alEnsayar}
            alResponder={async (guardada) => {
              if (guardada) decisiones.poner(guardada);
              await releer();
            }}
          />
          {/* Una pregunta a la vez. */}
          {!recuerdos.length && <PreguntaDeArchivos leido={leido} acciones={acciones} ias={ias} />}
          {detalle()}
        </div>
      </div>
    </Pantalla>
  );
}
