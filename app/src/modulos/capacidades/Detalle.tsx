import { useState } from "react";
import type { Conector, Skill } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { esDireccion } from "./FormularioConector";

const t = textos.integraciones;

type Comun = { ocupado: string | null; error: string | null; alQuitar: () => void };

/** Un argumento por línea: así un espacio dentro de uno no parece dos. */
const loQueAbre = ({ ficha }: Conector) => [ficha.programa, ...ficha.argumentos].map(visible).join("\n  ");

function Quitar({ pregunta, ocupado, alQuitar }: { pregunta: string; ocupado: boolean; alQuitar: () => void }) {
  const [seguro, setSeguro] = useState(false);
  if (!seguro) return <Boton onClick={() => setSeguro(true)}>{t.quitar}</Boton>;
  return (
    <div className="integraciones-seguro" role="group" aria-label={pregunta}>
      <span>{pregunta}</span>
      <Boton autoFocus onClick={() => setSeguro(false)}>
        {t.conservar}
      </Boton>
      <Boton variante="grana" aria-disabled={ocupado} onClick={alQuitar}>
        {t.siQuitar}
      </Boton>
    </div>
  );
}

type DeConector = Comun & { conector: Conector; alEncender: () => void; alApagar: () => void; alEditar: () => void };

export function DetalleConector({ conector, ocupado, error, alEncender, alApagar, alEditar, alQuitar }: DeConector) {
  const [aprobando, setAprobando] = useState(false);
  const { ficha, estado, herramientas } = conector;
  const web = esDireccion(ficha.programa);
  const pregunta = web ? t.aprobarWeb : t.aprobar;
  const faltan = estado.tipo === "FaltanVariables" ? estado.dato : [];
  return (
    <aside className="integraciones-panel" aria-label={ficha.nombre}>
      <h2>{ficha.nombre}</h2>
      {ficha.para_que && <p>{ficha.para_que}</p>}
      <h3>{web ? t.conecta : t.abre}</h3>
      <pre>{loQueAbre(conector)}</pre>
      {ficha.variables.length > 0 && (
        <>
          <h3>{t.claves}</h3>
          <ul>
            {ficha.variables.map((v) => (
              <li key={v}>
                <code>{v}</code> {faltan.includes(v) && <strong>{t.noEsta}</strong>}
              </li>
            ))}
          </ul>
          <small>{faltan.length ? t.comoPoner : t.clavesDetalle}</small>
        </>
      )}
      {estado.tipo === "NoAbrio" && (
        <div role="alert">
          <strong>{t.noAbrio}</strong>
          <pre>{visible(estado.dato)}</pre>
        </div>
      )}
      {estado.tipo !== "Apagado" && herramientas.length > 0 && (
        <>
          <h3>{t.ofrece}</h3>
          <ul className="integraciones-herramientas">
            {herramientas.map((h) => (
              <li key={h.nombre}>
                <code>{visible(h.nombre)}</code>
                <small>{visible(h.detalle)}</small>
              </li>
            ))}
          </ul>
          <small>{t.ofreceDetalle}</small>
        </>
      )}
      {error && <p role="alert">{error}</p>}
      {ocupado && <p role="status">{ocupado}</p>}
      {estado.tipo === "Apagado" && aprobando ? (
        <div className="integraciones-seguro" role="group" aria-label={pregunta}>
          <strong>{pregunta}</strong>
          <p>{web ? t.aprobarWebDetalle(ficha.variables.length > 0) : t.aprobarDetalle}</p>
          <Boton variante="principal" aria-disabled={!!ocupado} onClick={alEncender}>
            {web ? t.siConectar : t.siEncender}
          </Boton>
          <Boton autoFocus onClick={() => setAprobando(false)}>
            {t.todaviaNo}
          </Boton>
        </div>
      ) : (
        <div className="integraciones-botones">
          {estado.tipo === "Apagado" ? (
            <Boton variante="principal" onClick={() => setAprobando(true)}>
              {t.encender}
            </Boton>
          ) : (
            <>
              {estado.tipo !== "Listo" && (
                <Boton variante="principal" aria-disabled={!!ocupado} onClick={alEncender}>
                  {t.probar}
                </Boton>
              )}
              <Boton
                aria-disabled={!!ocupado}
                onClick={() => {
                  setAprobando(false);
                  alApagar();
                }}
              >
                {t.apagar}
              </Boton>
            </>
          )}
          <Boton onClick={alEditar}>{t.cambiar}</Boton>
          <Quitar pregunta={t.seguroConector} ocupado={!!ocupado} alQuitar={alQuitar} />
        </div>
      )}
    </aside>
  );
}

export function DetalleSkill({ skill, ocupado, error, alQuitar }: Comun & { skill: Skill }) {
  return (
    <aside className="integraciones-panel" aria-label={skill.nombre}>
      <h2>{skill.nombre}</h2>
      <p>{visible(skill.detalle)}</p>
      <p>{t.copia}</p>
      {skill.programas && <p>{t.conProgramas}</p>}
      {error && <p role="alert">{error}</p>}
      <div className="integraciones-botones">
        <Quitar pregunta={t.seguroSkill} ocupado={!!ocupado} alQuitar={alQuitar} />
      </div>
    </aside>
  );
}
