import { ChevronRight, Cloud, Eye, Plus, ShieldCheck, ShieldX } from "lucide-react";
import { useState } from "react";
import type { Proteccion, Proyecto } from "./contratos";
import type { Puente } from "./puente";
import { Agregar, excepcionesDe, Lista } from "./Excepciones";
import { ALaVista, Alcance, Aws, Comprobacion, Intentos } from "./modulos/aislamiento/Aislamiento";
import { comoEsta, useAislamiento } from "./modulos/aislamiento/useAislamiento";
import { CuandoPreguntan, SiemprePreguntan } from "./modulos/permisos/CuandoPreguntan";
import { useReglas } from "./modulos/permisos/useReglas";
import { textos } from "./textos/es";
import { Boton } from "./ui/Boton";
import { Mas } from "./ui/Mas";
import { Pantalla, type Marco } from "./ui/Pantalla";
import { Tarjeta } from "./ui/Tarjeta";
import "./PermisosDelProyecto.css";

const t = textos.excepciones;
const a = textos.aislamiento;
/** Las que caben sin recorrer la pantalla. */
const A_LA_VISTA = 2;

type Props = { puente: Puente; marco: Marco; aparte: React.ReactNode; proyecto: Proyecto; alGuardado: (proyecto: Proyecto) => void; alCambiar: (proteccion: Proteccion) => void };
type Viendo = "todo" | "excepciones" | "intentos" | "aLaVista" | "aws";

/** Hasta dónde alcanzan las IAs, cuándo preguntan y las excepciones. Se usa con `key` del proyecto. */
export function PermisosDelProyecto({ puente, marco, aparte, proyecto, alGuardado, alCambiar }: Props) {
  const reglas = useReglas(puente, proyecto, alGuardado);
  const aislamiento = useAislamiento(puente, proyecto, alCambiar);
  const [viendo, setViendo] = useState<Viendo>("todo");
  const [agregando, setAgregando] = useState(false);
  const { estado } = aislamiento;
  const excepciones = excepcionesDe(reglas, aislamiento);
  const ocupado = reglas.ocupado || aislamiento.ocupado;
  const dice = estado ? comoEsta(estado) : { dato: textos.ajustes.partesProyecto.permisos, detalle: aislamiento.error ?? textos.hilo.cargando };
  const error = reglas.error && !agregando && (
    <div className="vidrio denso aviso-suelto" role="alert">
      <p>{reglas.error}</p>
    </div>
  );
  const nueva = agregando && <Agregar puente={puente} reglas={reglas} aislamiento={aislamiento} alCerrar={() => setAgregando(false)} />;
  const agregar = !agregando && (
    <Boton onClick={() => setAgregando(true)}>
      <Plus size={16} aria-hidden="true" /> {t.agregar}
    </Boton>
  );

  if (viendo !== "todo")
    return (
      <Pantalla {...marco} aparte={aparte} dato={viendo === "excepciones" ? t.cuantas(excepciones.length) : dice.dato} detalle={viendo === "excepciones" ? t.detalle : dice.detalle} acciones={<Boton onClick={() => setViendo("todo")}>{t.volver}</Boton>}>
        {error}
        {viendo === "excepciones" ? (
          <>
            {nueva}
            <Tarjeta vidrio="denso" aria-label={t.titulo} pie={agregar}>
              {excepciones.length ? <Lista excepciones={excepciones} ocupado={ocupado} /> : <p>{t.ninguna}</p>}
            </Tarjeta>
          </>
        ) : viendo === "intentos" ? (
          <Intentos aislamiento={aislamiento} />
        ) : viendo === "aws" ? (
          <Aws puente={puente} proyecto={proyecto} aislamiento={aislamiento} />
        ) : (
          <ALaVista />
        )}
      </Pantalla>
    );

  return (
    <Pantalla
      {...marco}
      aparte={aparte}
      dato={dice.dato}
      detalle={dice.detalle}
      acciones={
        <>
          <Mas
            grupos={[
              [
                { id: "intentos", nombre: a.intentos, detalle: estado ? a.cuantosIntentos(estado.intentos.length) : undefined, icono: ShieldX, alElegir: () => setViendo("intentos") },
                { id: "vista", nombre: a.expuesto, icono: Eye, alElegir: () => setViendo("aLaVista") },
                { id: "aws", nombre: a.aws.titulo, icono: Cloud, alElegir: () => setViendo("aws") },
              ],
            ]}
          />
          <Boton title={a.comprobarDetalle} disabled={!estado || ocupado} onClick={() => void aislamiento.comprobar()}>
            <ShieldCheck size={16} aria-hidden="true" /> {aislamiento.comprobando ? a.comprobando : a.comprobar}
          </Boton>
        </>
      }
    >
      {error}
      <Comprobacion aislamiento={aislamiento} />
      {nueva}
      <div className="lado-a-lado permisos-rejilla">
        <Alcance aislamiento={aislamiento} callada={agregando} />
        <CuandoPreguntan reglas={reglas} modo={proyecto.reglas.modo} abierto={estado?.nivel === "Abierto"} />
        <SiemprePreguntan />
        <Tarjeta
          titulo={t.cuantas(excepciones.length)}
          aparte={agregar}
          pie={
            excepciones.length > A_LA_VISTA && (
              <button type="button" className="enlace" onClick={() => setViendo("excepciones")}>
                {t.verTodas} <ChevronRight size={16} aria-hidden="true" />
              </button>
            )
          }
        >
          {excepciones.length ? <Lista excepciones={excepciones.slice(0, A_LA_VISTA)} ocupado={ocupado} /> : <p className="apoyo">{t.ninguna}</p>}
        </Tarjeta>
      </div>
    </Pantalla>
  );
}
