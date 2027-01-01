import { ChevronDown, ChevronRight, Download, RefreshCw } from "lucide-react";
import { useState, type ReactNode } from "react";
import type { CuotaDeIa, Ia } from "../../contratos";
import type { Motor } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { visible } from "../../ui/BloqueGrana";
import { cifra, informo, tokens } from "../../ui/formato";
import { hora } from "../../ui/hora";
import { Mas } from "../../ui/Mas";
import { Cifras } from "../../ui/Cifras";
import { Pantalla } from "../../ui/Pantalla";
import { Tarjeta } from "../../ui/Tarjeta";
import { useAhora } from "../../ui/useAhora";
import { lleva, llena, vencida } from "./cuotas";
import { usable } from "./eleccion";
import { delTope, type Gastos } from "./gasto";
import { Medidor } from "./Medidor";
import "./motores.css";

const t = textos.motores;

type Props = {
  motores: Motor[] | null;
  cuotas: Partial<Record<Ia, CuotaDeIa>>;
  gastos: Gastos;
  /** La que seguiría en el proyecto elegido si esa se agota. */
  sigue: (ia: Ia) => Ia | null;
  actualizar: () => Promise<void>;
  alInstalar: (ia?: Ia) => void;
  /** Cuánto se usó por día y en qué se fue. */
  porDia: ReactNode;
  enQue: ReactNode;
};

/** Lo que lleva cada IA de su límite, y a qué hora vuelve. */
export function Motores({ motores, cuotas, gastos, sigue, actualizar, alInstalar, porDia, enQue }: Props) {
  const ahora = useAhora();
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [abierta, setAbierta] = useState<Ia | null>(null);

  async function pedir() {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await actualizar();
    } catch (e) {
      setError(explicar(e));
    }
    setOcupado(false);
  }

  const todas = (motores ?? []).map((m) => {
    const cuota = cuotas[m.ia];
    const suyo = lleva(cuota, ahora);
    const tope = gastos[m.ia] ? delTope(gastos[m.ia]!) : null;
    const vigentes = (cuota?.ventanas ?? []).filter((v) => !vencida(v, ahora));
    // La hora que se enseña es la del límite que va más apretado.
    const peor = [...vigentes].sort((a, b) => Number(a.grupo !== null) - Number(b.grupo !== null) || b.usado - a.usado)[0];
    return { m, cuota, agotada: suyo.agotada, usado: suyo.usado ?? tope?.usado ?? null, vuelve: suyo.hasta ?? peor?.reinicio ?? null, delMes: !!tope && suyo.usado === null };
  });
  const primera = todas.filter((x) => usable(x.m) && (x.usado !== null || x.agotada)).sort((a, b) => Number(b.agotada) - Number(a.agotada) || (b.usado ?? 0) - (a.usado ?? 0))[0];
  const otra = primera && sigue(primera.m.ia);
  return (
    <Pantalla
      abajo
      sobre={t.tusIas}
      dato={!motores ? t.revisando : !primera ? (todas.some((x) => usable(x.m)) ? t.listas(todas.filter((x) => usable(x.m)).length) : t.ningunaLista) : primera.agotada ? t.agoto(textos.ias[primera.m.ia]) : t.va(textos.ias[primera.m.ia], Math.floor(primera.usado!))}
      detalle={primera ? [primera.vuelve && t.vuelveFrase(hora(primera.vuelve)), otra && (primera.agotada ? t.ahoraSigue : t.siSeAgota)(textos.ias[otra])].filter(Boolean).join(" ") || t.cadaCuenta : t.cadaCuenta}
      acciones={
        <>
          <Mas grupos={[[{ id: "instalar", nombre: textos.guiaCli.abrir, icono: Download, alElegir: () => alInstalar() }]]} />
          <Boton aria-disabled={ocupado} onClick={() => void pedir()}>
            <RefreshCw size={16} aria-hidden="true" /> {ocupado ? t.actualizando : t.actualizar}
          </Boton>
        </>
      }
    >
      {error && (
        <p className="vidrio denso aviso-suelto" role="alert">
          {error}
        </p>
      )}
      <div className="lado-a-lado motores">
        <Tarjeta titulo={t.cuantoLlevas} aparte={<small className="apoyo motores-vuelve">{t.columnaVuelve}</small>}>
          <ul className="lista">
            {todas.map(({ m, cuota, agotada, usado, vuelve, delMes }) => {
              const bien = usable(m);
              const abre = abierta === m.ia;
              const Flecha = abre ? ChevronDown : ChevronRight;
              const nombre = textos.ias[m.ia];
              return (
                <li key={m.ia} className={`ia-${m.ia}`}>
                  <button type="button" className="renglon motores-ia" aria-expanded={abre} onClick={() => setAbierta(abre ? null : m.ia)}>
                    <span className="punto" aria-hidden="true" />
                    <strong>{nombre}</strong>
                    {bien && (usado !== null || agotada) ? (
                      <>
                        <span className={`barra ${agotada ? "llena" : ""}`} role="meter" aria-label={nombre} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.floor(agotada ? 100 : usado!)}>
                          <span style={{ width: `${agotada ? 100 : usado}%` }} />
                        </span>
                        <span className="motores-cifra">{agotada ? t.sinCuota : <Cifras texto={`${Math.floor(usado!)} %`} />}</span>
                      </>
                    ) : (
                      <span className="apoyo motores-nota">{bien ? (gastos[m.ia]?.suma && informo(gastos[m.ia]!.suma!) ? t.gasto.esteMes(cifra(tokens(gastos[m.ia]!.suma!))) : t.noDisponible) : (m.problema ?? t.noDisponible)}</span>
                    )}
                    <small className="motores-vuelve">{delMes ? t.esteMes : bien && vuelve ? hora(vuelve) : ""}</small>
                    <Flecha size={16} aria-hidden="true" />
                  </button>
                  {bien && m.problema && <p className="apoyo motores-problema">{visible(m.problema)}</p>}
                  {abre && <Detalle m={m} cuota={cuota} ahora={ahora} tope={gastos[m.ia] ? delTope(gastos[m.ia]!) : null} alInstalar={() => alInstalar(m.ia)} />}
                </li>
              );
            })}
          </ul>
        </Tarjeta>
        {porDia}
      </div>
      {enQue}
    </Pantalla>
  );
}

/** Cada límite que informó, con su hora; y qué no se sabe. */
function Detalle({ m, cuota, ahora, tope, alInstalar }: { m: Motor; cuota: CuotaDeIa | undefined; ahora: number; tope: ReturnType<typeof delTope>; alInstalar: () => void }) {
  const nombre = textos.ias[m.ia];
  return (
    <div className="casilla motores-detalle">
      {(cuota?.ventanas ?? []).map((v, i) => (
        <Medidor
          key={i}
          ia={m.ia}
          ventana={v}
          ahora={ahora}
          detalle={[v.grupo, vencida(v, ahora) ? null : v.reinicio === null ? t.sinReinicio : (llena(v, ahora) ? t.vuelve : t.reinicia)(hora(v.reinicio))].filter(Boolean).join(". ")}
        />
      ))}
      {tope && <Medidor ia={m.ia} ventana={tope} ahora={ahora} nombre={t.gasto.tuTope} detalle={tope.usado >= 100 ? t.gasto.pasado : undefined} />}
      <small>
        {[
          m.version && t.version(m.version),
          t.noInforma[m.ia] ?? (cuota?.leida ? t.informado(nombre, t.hace(Math.max(0, Math.floor((ahora - cuota.leida) / 60_000)))) : t.sinInforme(nombre)),
          cuota?.problema && !t.noInforma[m.ia] && `${t.problema} ${visible(cuota.problema)}`,
        ]
          .filter(Boolean)
          .map((x) => `${String(x).replace(/\.$/, "")}.`)
          .join(" ")}
      </small>
      {!usable(m) && (
        <div>
          <Boton onClick={alInstalar}>{t.comoInstalar}</Boton>
        </div>
      )}
    </div>
  );
}
