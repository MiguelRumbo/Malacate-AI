import { useState } from "react";
import type { Conector, ConectorDeCuenta, Ia, Skill } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { esDireccion } from "./FormularioConector";

const t = textos.integraciones;

type Comun = { ocupado: string | null; error: string | null };
type DeMalacate = Comun & { ias: Ia[]; alRepartir: (ia: Ia) => void; alQuitar: () => void };

/** Un argumento por línea: así un espacio dentro de uno no parece dos. */
const loQueAbre = ({ ficha }: Conector) => [ficha.programa, ...ficha.argumentos].map(visible).join("\n  ");

function Quitar({ pregunta, ocupado, alQuitar }: { pregunta: string; ocupado: boolean; alQuitar: () => void }) {
  const [seguro, setSeguro] = useState(false);
  if (!seguro)
    return (
      <Boton className="boton-liso" onClick={() => setSeguro(true)}>
        {t.quitar}
      </Boton>
    );
  return (
    <div className="casilla pregunta-seguro" role="group" aria-label={pregunta}>
      <p>{pregunta}</p>
      <div>
        <Boton variante="grana" aria-disabled={ocupado} onClick={alQuitar}>
          {t.siQuitar}
        </Boton>
        <Boton autoFocus onClick={() => setSeguro(false)}>
          {t.conservar}
        </Boton>
      </div>
    </div>
  );
}

/** Un interruptor por IA del proyecto. */
const Quienes = ({ nombre, suyas, ias, ocupado, alRepartir }: { nombre: string; suyas: Ia[]; ias: Ia[]; ocupado: boolean; alRepartir: (ia: Ia) => void }) => (
  <div role="group" aria-label={t.quienes}>
    <p className="apoyo">{t.quienes}</p>
    {ias.map((ia) => (
      <Renglon
        key={ia}
        className={`ia-${ia}`}
        nombre={
          <>
            <span className="punto" aria-hidden="true" /> {textos.ias[ia]}
          </>
        }
      >
        <Interruptor etiqueta={t.usa(textos.ias[ia], nombre)} encendido={suyas.includes(ia)} disabled={ocupado} alCambiar={() => alRepartir(ia)} />
      </Renglon>
    ))}
  </div>
);

type DeConector = DeMalacate & { conector: Conector; alEncender: () => void; alApagar: () => void; alEditar: () => void };

export function DetalleConector({ conector, ias, ocupado, error, alRepartir, alEncender, alApagar, alEditar, alQuitar }: DeConector) {
  const [aprobando, setAprobando] = useState(false);
  const { ficha, estado, herramientas } = conector;
  const web = esDireccion(ficha.programa);
  const pregunta = web ? t.aprobarWeb : t.aprobar;
  const faltan = estado.tipo === "FaltanVariables" ? estado.dato : [];
  const apagado = estado.tipo === "Apagado";
  return (
    <Tarjeta className="recorre" titulo={ficha.nombre} nota={ficha.para_que} aria-label={ficha.nombre}>
      {apagado && aprobando ? (
        <div className="casilla pregunta-seguro" role="group" aria-label={pregunta}>
          <strong>{pregunta}</strong>
          <pre className="comando">{loQueAbre(conector)}</pre>
          <p>{web ? t.aprobarWebDetalle(ficha.variables.length > 0) : t.aprobarDetalle}</p>
          <div>
            <Boton variante="principal" aria-disabled={!!ocupado} onClick={alEncender}>
              {web ? t.siConectar : t.siEncender}
            </Boton>
            <Boton autoFocus onClick={() => setAprobando(false)}>
              {t.todaviaNo}
            </Boton>
          </div>
        </div>
      ) : (
        <Renglon nombre={t.encendido} detalle={apagado ? t.apagado : t.cadaUso}>
          <Interruptor etiqueta={`${t.encender}: ${ficha.nombre}`} encendido={!apagado} disabled={!!ocupado} alCambiar={() => (apagado ? setAprobando(true) : alApagar())} />
        </Renglon>
      )}
      {estado.tipo === "NoAbrio" && (
        <div role="alert">
          <strong>{t.noAbrio}</strong>
          <pre className="comando">{visible(estado.dato)}</pre>
        </div>
      )}
      {faltan.length > 0 && (
        <p role="alert">
          {t.faltaClave(faltan.join(", "))} {t.comoPoner}
        </p>
      )}
      {!apagado && estado.tipo !== "Listo" && (
        <div className="campo-acciones">
          <Boton variante="principal" aria-disabled={!!ocupado} onClick={alEncender}>
            {t.probar}
          </Boton>
        </div>
      )}
      <Quienes nombre={ficha.nombre} suyas={conector.ias} {...{ ias, alRepartir }} ocupado={!!ocupado} />
      <details>
        <summary>{web ? t.conecta : t.abre}</summary>
        <pre className="comando">{loQueAbre(conector)}</pre>
        {ficha.variables.length > 0 && (
          <p className="apoyo">
            {t.claves}: {ficha.variables.map((v) => <code key={v}>{v} </code>)}. {t.clavesDetalle}
          </p>
        )}
      </details>
      {!apagado && herramientas.length > 0 && (
        <details>
          <summary>{t.ofrece(herramientas.length)}</summary>
          <ul className="lista">
            {herramientas.map((h) => (
              <li key={h.nombre}>
                <Renglon nombre={<code>{visible(h.nombre)}</code>} detalle={visible(h.detalle)} />
              </li>
            ))}
          </ul>
          <p className="apoyo">{t.ofreceDetalle}</p>
        </details>
      )}
      {error && <p role="alert">{error}</p>}
      {ocupado && <p role="status">{ocupado}</p>}
      <div className="tarjeta-pie">
        <Boton onClick={alEditar}>{t.cambiar}</Boton>
        <Quitar pregunta={t.seguroConector} ocupado={!!ocupado} alQuitar={alQuitar} />
      </div>
    </Tarjeta>
  );
}

export function DetalleSkill({ skill, ias, ocupado, error, alRepartir, alQuitar }: DeMalacate & { skill: Skill }) {
  return (
    <Tarjeta className="recorre" titulo={skill.nombre} nota={t.skillTuya} aria-label={skill.nombre}>
      <p>{visible(skill.detalle)}</p>
      <Quienes nombre={skill.nombre} suyas={skill.ias} {...{ ias, alRepartir }} ocupado={!!ocupado} />
      <p className="apoyo">
        {t.copia} {skill.programas && t.conProgramas}
      </p>
      {error && <p role="alert">{error}</p>}
      <div className="tarjeta-pie">
        <Quitar pregunta={t.seguroSkill} ocupado={!!ocupado} alQuitar={alQuitar} />
      </div>
    </Tarjeta>
  );
}

/** Uno que la IA ya tiene en la cuenta de la persona: no se puede dar a otra. */
export function DetalleDeCuenta({ conector: c, ocupado, error, alUsar }: Comun & { conector: ConectorDeCuenta; alUsar: () => void }) {
  const nombre = visible(c.nombre);
  return (
    <Tarjeta
      className={`recorre ia-${c.ia}`}
      titulo={nombre}
      nota={
        <>
          <span className="punto" aria-hidden="true" /> {t.skillsDeCuenta(t.servicios[c.ia] ?? textos.ias[c.ia])}
        </>
      }
      aria-label={nombre}
    >
      <p>{t.cadaUso}</p>
      <div className="lista">
        <Renglon nombre={t.usarAqui} detalle={!c.listo && t.porConectar}>
          <Interruptor etiqueta={t.usarDeCuenta(nombre)} encendido={c.usa} disabled={!!ocupado || (!c.listo && !c.usa)} alCambiar={alUsar} />
        </Renglon>
        <Renglon nombre={t.compartir} detalle={t.noSeComparte} />
      </div>
      {error && <p role="alert">{error}</p>}
    </Tarjeta>
  );
}
