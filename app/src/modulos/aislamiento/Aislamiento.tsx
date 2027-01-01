import { ShieldOff } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { Nivel, Proteccion, Proyecto } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { hora } from "../../ui/hora";
import { Radios, Renglon, Tarjeta } from "../../ui/Tarjeta";
import type { AislamientoDelProyecto } from "./useAislamiento";
import "../../ui/Campo.css";
import "./aislamiento.css";

const t = textos.aislamiento;
const NIVELES: Nivel[] = ["SoloMirar", "Cerrado", "Protegido", "Abierto"];

/** Hasta dónde alcanzan las IAs de este proyecto. */
export function Alcance({ aislamiento: { estado, ocupado, error, guardar }, callada }: { aislamiento: AislamientoDelProyecto; /** El error ya se dice en otro lado. */ callada: boolean }) {
  const real = estado?.soporte.tipo === "Real";
  return (
    <Tarjeta titulo={t.hasta} className="recorre">
      {error && !callada && <p role="alert">{error}</p>}
      {estado && (
        <Radios
          etiqueta={t.hasta}
          nombre="nivel"
          valor={estado.nivel}
          disabled={ocupado}
          opciones={NIVELES.map((id) => ({ id, ...t.niveles[id], apagada: !real && id !== "Abierto" }))}
          alElegir={(nivel) => void guardar({ nivel })}
        />
      )}
      {estado && estado.nivel !== "Abierto" && estado.sin_ellas.map(([ia, porQue]) => <p key={ia} className="apoyo">{t.sinElla(ia, porQue)}</p>)}
    </Tarjeta>
  );
}

/** Lo que Malacate intentó saltarse y qué pasó. */
export function Comprobacion({ aislamiento: { probado, olvidar } }: { aislamiento: AislamientoDelProyecto }) {
  if (!probado) return null;
  const mal = probado.filter((p) => p.debia && !p.bloqueado);
  return (
    <Tarjeta vidrio="denso" titulo={mal.length ? t.fallo(mal.length) : t.aguanta} nota={t.comprobarDetalle} aria-label={t.resultado} pie={<Boton onClick={olvidar}>{t.cerrar}</Boton>}>
      <ul className="aislamiento-pruebas" aria-label={t.resultado}>
        {probado.map((p) => (
          <li key={p.que} data-mal={p.debia && !p.bloqueado}>
            <Renglon nombre={t.trucos[p.que]} detalle={p.detalle && visible(p.detalle)}>
              <small>{p.bloqueado ? t.bloqueado : p.debia ? t.paso : t.permitido}</small>
            </Renglon>
          </li>
        ))}
      </ul>
    </Tarjeta>
  );
}

/** Lo que una IA quiso alcanzar y el sistema no dejó. */
export function Intentos({ aislamiento: { estado } }: { aislamiento: AislamientoDelProyecto }) {
  return (
    <Tarjeta vidrio="denso" titulo={t.intentos} nota={t.intentosDetalle}>
      {!estado?.intentos.length && <p>{t.sinIntentos}</p>}
      <ul className="lista">
        {estado?.intentos.map((i) => (
          <li key={i.que}>
            <Renglon nombre={<code>{visible(i.que)}</code>} detalle={t.veces(i.veces, hora(i.ultimo / 1000))} />
          </li>
        ))}
      </ul>
    </Tarjeta>
  );
}

/** Lo que ningún modo tapa. */
export const ALaVista = () => (
  <Tarjeta vidrio="denso" titulo={t.expuesto}>
    <ul className="aislamiento-expuesto">
      {t.expuestos.map((algo) => (
        <li key={algo}>{algo}</li>
      ))}
    </ul>
  </Tarjeta>
);

/** Lo que la persona ya hacía a mano: un contenedor con claves de solo lectura, conectado como MCP. */
export function Aws({ puente, proyecto, aislamiento: { ocupado, pedir, error } }: { puente: Puente; proyecto: Proyecto; aislamiento: AislamientoDelProyecto }) {
  const [carpeta, setCarpeta] = useState<string | null>(null);
  const [region, setRegion] = useState("us-east-1");
  const [hecho, setHecho] = useState(false);
  const crear = (e: FormEvent) => {
    e.preventDefault();
    void pedir(t.guardando, async () => {
      const argumentos = await puente.contenedorDeAws(region.trim());
      await puente.crearConector(proyecto.id, { nombre: t.aws.nombre, para_que: t.aws.paraQue, programa: "docker", argumentos, variables: [] }, proyecto.reglas.ias);
      setHecho(true);
    });
  };
  return (
    <Tarjeta vidrio="denso" titulo={t.aws.titulo} nota={t.aws.detalle}>
      <ol className="aislamiento-expuesto">
        {t.aws.pasos.map((paso) => (
          <li key={paso}>{paso}</li>
        ))}
      </ol>
      <form className="formulario" onSubmit={crear}>
        <div className="campo-acciones">
          <Boton disabled={ocupado} onClick={() => void puente.elegirCarpeta().then((c) => c && setCarpeta(c))}>
            {t.aws.elegir}
          </Boton>
          {carpeta && <code>{visible(carpeta)}</code>}
        </div>
        <label className="campo">
          <span>{t.aws.region}</span>
          <input type="text" spellCheck={false} value={region} onChange={(e) => setRegion(e.target.value)} />
        </label>
        {error && <p role="alert">{error}</p>}
        <div className="campo-acciones">
          <Boton type="submit" variante="principal" disabled={ocupado || !carpeta || !region.trim()}>
            {t.aws.crear}
          </Boton>
        </div>
      </form>
      {hecho && <p role="status">{t.aws.hecho}</p>}
    </Tarjeta>
  );
}

/** Junto a la caja, solo cuando algo trabaja sin bloqueo: cómo está de verdad, no lo que se le pidió a la IA. */
export function Escudo({ proteccion: { nivel, sin_ellas, no_abren }, alAbrir }: { proteccion: Proteccion; alAbrir: () => void }) {
  // La que aquí no se abre no se salta nada.
  const sueltas = sin_ellas.filter(([ia]) => !no_abren.some(([cual]) => cual === ia)).map(([ia]) => textos.ias[ia]);
  if (nivel !== "Abierto" && !sueltas.length) return null;
  return (
    <Boton className="boton-liso" title={t.escudo} onClick={alAbrir}>
      <ShieldOff size={16} aria-hidden="true" /> {nivel === "Abierto" ? t.sinBloqueo : t.sueltas(sueltas)}
    </Boton>
  );
}
