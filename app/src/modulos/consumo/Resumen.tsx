import { ChevronRight } from "lucide-react";
import { useState } from "react";
import type { Filtro } from "../../contratos";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Menu } from "../../ui/Menu";
import { Tarjeta } from "../../ui/Tarjeta";
import { conPrecio, dato, dinero, informo, numero, tokens } from "../../ui/formato";
import { Barras } from "./Barras";
import { desde, PERIODOS, porDia, useLeido, type Periodo } from "./leer";
import "./consumo.css";

const t = textos.consumo;

type Props = { puente: Puente; nombreHilo: (id: number) => string; alVerTodo: () => void };

/** Cuánto se usó en todos los proyectos: dos tarjetas de «Tus IAs». */
export function useResumen({ puente, nombreHilo, alVerTodo }: Props) {
  const [periodo, setPeriodo] = useState<Periodo>("mes");
  const [version, setVersion] = useState(0);
  const filtro: Filtro = { proyecto: null, hilo: null, desde: desde(periodo), hasta: null };
  const leido = useLeido(JSON.stringify([filtro, version]), () =>
    Promise.all([puente.consumo(filtro, "Dia"), puente.consumo(filtro, "Hilo"), puente.usos(filtro).catch(() => null)]),
  );
  const [dia, hilo, usos] = leido?.dato ?? [];
  const total = dia?.total;
  const puntos = dia ? porDia(dia.filas) : [];
  const porDiaTarjeta = (
    <Tarjeta
      titulo={!leido ? t.cargando : !total ? t.fallo : total.turnos === 0 ? t.nadaAun : informo(total) ? t.deTokens(dato(total, tokens(total))) : t.sinDato}
      aparte={<Menu etiqueta={t.periodo} valor={periodo} opciones={PERIODOS} alElegir={(p) => setPeriodo(p as Periodo)} />}
      className="consumo-resumen"
      pie={
        total &&
        total.turnos > 0 && (
          <div>
            <span>{conPrecio(total) ? t.porApi(dinero(total)) : dinero(total)}</span>
            <small>{t.conTusPlanes}</small>
          </div>
        )
      }
    >
      {leido?.error && (
        <p role="alert">
          {leido.error} <Boton onClick={() => setVersion(version + 1)}>{textos.fallo.reintentar}</Boton>
        </p>
      )}
      {total?.turnos === 0 && <p className="apoyo">{periodo === "todo" ? t.vacioDetalle : t.vacioPeriodoDetalle}</p>}
      {puntos.length > 0 && <Barras sinTabla titulo={t.porDia} columna={t.dia} puntos={puntos} />}
    </Tarjeta>
  );

  const masUsado = usos?.filas.filter((f) => f.clase !== "Plugin" && f.suma.veces > 0).sort((a, b) => b.suma.veces - a.suma.veces)[0];
  const hilos = [...(hilo?.filas ?? [])].filter((f) => f.clave !== null && informo(f.suma)).sort((a, b) => tokens(b.suma) - tokens(a.suma)).slice(0, masUsado ? 2 : 3);
  const casillas = [
    ...hilos.map((f, i) => ({ clave: `hilo-${f.clave}`, nombre: nombreHilo(Number(f.clave)), detalle: i ? dato(f.suma, tokens(f.suma)) : t.elHiloMas(dato(f.suma, tokens(f.suma))) })),
    ...(masUsado ? [{ clave: "uso", nombre: visible(masUsado.nombre) || t.usos.sinNombre, detalle: t.masUsado[masUsado.clase](numero(masUsado.suma.veces)) }] : []),
  ];
  const enQue = casillas.length > 0 && (
    <Tarjeta
      titulo={t.enQue}
      aparte={
        <button type="button" className="enlace" onClick={alVerTodo}>
          {t.verTodo} <ChevronRight size={16} aria-hidden="true" />
        </button>
      }
    >
      <div className="consumo-casillas">
        {casillas.map((c) => (
          <div key={c.clave} className="casilla">
            <strong>{c.nombre}</strong>
            <small>{c.detalle}</small>
          </div>
        ))}
      </div>
    </Tarjeta>
  );
  return { porDia: porDiaTarjeta, enQue };
}
