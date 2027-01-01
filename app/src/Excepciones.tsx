import { FolderPlus, X } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { ClaseRegla, Nivel, Restricciones } from "./contratos";
import type { Puente } from "./puente";
import type { AislamientoDelProyecto } from "./modulos/aislamiento/useAislamiento";
import type { ReglasDelProyecto } from "./modulos/permisos/useReglas";
import { textos } from "./textos/es";
import { visible } from "./ui/BloqueGrana";
import { Boton } from "./ui/Boton";
import { Menu } from "./ui/Menu";
import { Renglon, Tarjeta } from "./ui/Tarjeta";

const t = textos.excepciones;

/** Cada clase conserva su significado: la lista se ve junta, pero se guarda donde siempre. */
export type Clase = ClaseRegla | "Leer" | "Escribir" | "Internet" | "Puerto" | "Variable" | "ConClaves" | "ConectorSuelto";
type Excepcion = {
  clave: string;
  clase: Clase;
  valor: string;
  quitar: () => Promise<boolean>;
  /** En qué modo vale, si ahora no. */
  noCuenta: string | null;
};

/** Las que la persona agrega aquí; las otras tres nacen al responder un permiso. */
const DE_AQUI = ["Freno", "Leer", "Escribir", "Internet", "Puerto", "Variable", "ConClaves", "ConectorSuelto"] as const;
type DeAqui = (typeof DE_AQUI)[number];
const LISTAS = { Leer: "leer", Escribir: "escribir", Internet: "sitios", Variable: "variables", ConClaves: "a_la_vista" } as const satisfies Partial<Record<Clase, keyof Restricciones>>;

const VALE: Partial<Record<Clase, Nivel[]>> = {
  Leer: ["SoloMirar", "Cerrado", "Protegido"],
  Escribir: ["Cerrado", "Protegido"],
  Internet: ["Cerrado"],
  Puerto: ["Cerrado", "Protegido"],
  Variable: ["SoloMirar", "Cerrado", "Protegido"],
  ConClaves: ["SoloMirar", "Cerrado", "Protegido"],
  ConectorSuelto: ["SoloMirar", "Cerrado", "Protegido"],
};

const quitarDe = <T,>(lista: T[], valor: T) => lista.filter((x) => x !== valor);

/** Todo lo que se sale de lo elegido arriba, en una sola lista. */
export function excepcionesDe(reglas: ReglasDelProyecto, { estado, conectores, guardar }: AislamientoDelProyecto): Excepcion[] {
  const r = estado?.restricciones;
  const no = (clase: Clase) => {
    const vale = VALE[clase];
    return !vale || !estado || vale.includes(estado.nivel) ? null : t.soloEn(vale.map((n) => textos.aislamiento.niveles[n].nombre));
  };
  const deLista = (clase: keyof typeof LISTAS): Excepcion[] =>
    (r?.[LISTAS[clase]] ?? []).map((valor) => ({ clave: `${clase} ${valor}`, clase, valor, noCuenta: no(clase), quitar: () => guardar({ [LISTAS[clase]]: quitarDe(r![LISTAS[clase]], valor) }) }));
  return [
    ...(reglas.lista ?? []).map((x): Excepcion => ({ clave: `r${x.id}`, clase: x.clase, valor: x.texto, noCuenta: null, quitar: () => reglas.quitar(x.id) })),
    ...deLista("Leer"),
    ...deLista("Escribir"),
    ...deLista("Internet"),
    ...(r?.puertos ?? []).map((p): Excepcion => ({ clave: `Puerto ${p}`, clase: "Puerto", valor: String(p), noCuenta: no("Puerto"), quitar: () => guardar({ puertos: quitarDe(r!.puertos, p) }) })),
    ...deLista("Variable"),
    ...deLista("ConClaves"),
    ...(r?.conectores_libres ?? []).map(
      (id): Excepcion => ({
        clave: `ConectorSuelto ${id}`,
        clase: "ConectorSuelto",
        valor: conectores.find((c) => c.id === id)?.ficha.nombre ?? t.conector(id),
        noCuenta: no("ConectorSuelto"),
        quitar: () => guardar({ conectores_libres: quitarDe(r!.conectores_libres, id) }),
      }),
    ),
  ];
}

export function Lista({ excepciones, ocupado }: { excepciones: Excepcion[]; ocupado: boolean }) {
  return (
    <ul className="lista">
      {excepciones.map((e) => {
        const valor = visible(e.valor);
        return (
          <li key={e.clave}>
            <Renglon nombre={e.clase === "Freno" || e.clase === "ConectorSuelto" ? valor : <code>{valor}</code>} detalle={[t.clases[e.clase].es, e.noCuenta].filter(Boolean).join(". ")}>
              <Boton className="boton-icono boton-liso" aria-label={t.quitar(valor)} title={t.quitar(valor)} disabled={ocupado} onClick={() => void e.quitar()}>
                <X size={16} aria-hidden="true" />
              </Boton>
            </Renglon>
          </li>
        );
      })}
    </ul>
  );
}

type PropsAgregar = { puente: Puente; reglas: ReglasDelProyecto; aislamiento: AislamientoDelProyecto; alCerrar: () => void };

/** Una a la vez: primero de qué clase es, para que se vea qué abre. */
export function Agregar({ puente, reglas, aislamiento, alCerrar }: PropsAgregar) {
  const [clase, setClase] = useState<DeAqui>("Freno");
  const [valor, setValor] = useState("");
  const { estado, tapados, conectores, guardar } = aislamiento;
  const r = estado?.restricciones;
  const { es, detalle, marcador } = t.clases[clase];
  const ocupado = reglas.ocupado || aislamiento.ocupado;
  const error = reglas.error ?? aislamiento.error;
  const sueltos = conectores.filter((c) => !r?.conectores_libres.includes(c.id));
  const opciones = clase === "ConClaves" ? (tapados ?? []).filter((x) => !r?.a_la_vista.includes(x)).map((x) => ({ id: x, nombre: visible(x) })) : clase === "ConectorSuelto" ? sueltos.map((c) => ({ id: String(c.id), nombre: visible(c.ficha.nombre) })) : null;

  async function agregar(texto: string) {
    const limpio = texto.trim();
    if (!limpio || (clase !== "Freno" && !r)) return;
    let bien = false;
    if (clase === "Freno") bien = await reglas.frenar(limpio);
    else if (clase === "Puerto") {
      const puerto = Number(limpio);
      if (!Number.isInteger(puerto) || puerto <= 0 || puerto > 65_535) return;
      bien = r!.puertos.includes(puerto) || (await guardar({ puertos: [...r!.puertos, puerto] }));
    } else if (clase === "ConectorSuelto") bien = await guardar({ conectores_libres: [...r!.conectores_libres, Number(limpio)] });
    else {
      const campo = LISTAS[clase];
      bien = r![campo].includes(limpio) || (await guardar({ [campo]: [...r![campo], limpio] }));
    }
    if (bien) alCerrar();
  }

  return (
    <Tarjeta vidrio="denso" titulo={t.nueva}>
      <form
        className="formulario"
        onSubmit={(e: FormEvent) => {
          e.preventDefault();
          void agregar(valor);
        }}
      >
        <Menu
          etiqueta={t.clase}
          valor={clase}
          opciones={DE_AQUI.map((id) => ({ id, nombre: t.clases[id].es, detalle: t.clases[id].detalle, apagada: id !== "Freno" && !r }))}
          alElegir={(c) => {
            setClase(c as DeAqui);
            setValor("");
          }}
        />
        <p className="apoyo">{detalle}</p>
        {opciones ? (
          opciones.length ? (
            <Menu etiqueta={es} valor={valor} opciones={opciones} alElegir={setValor} />
          ) : (
            <p>{t.sinOpciones[clase as "ConClaves" | "ConectorSuelto"]}</p>
          )
        ) : (
          <div className="excepciones-campo">
            <input autoFocus className="entrada" type="text" spellCheck={false} aria-label={es} placeholder={marcador} value={valor} onChange={(e) => setValor(e.target.value)} />
            {(clase === "Leer" || clase === "Escribir") && (
              <Boton className="boton-icono" aria-label={t.elegir} title={t.elegir} disabled={ocupado} onClick={() => void puente.elegirCarpeta().then((c) => c && setValor(c))}>
                <FolderPlus size={16} aria-hidden="true" />
              </Boton>
            )}
          </div>
        )}
        {error && <p role="alert">{error}</p>}
        <div className="campo-acciones">
          <Boton type="submit" variante="principal" disabled={ocupado || !valor.trim()}>
            {t.agregar}
          </Boton>
          <Boton onClick={alCerrar}>{t.cancelar}</Boton>
        </div>
      </form>
      <p className="apoyo">{t.nacen}</p>
    </Tarjeta>
  );
}
