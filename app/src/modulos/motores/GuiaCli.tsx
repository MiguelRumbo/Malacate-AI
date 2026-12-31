import { useState } from "react";
import type { Ia } from "../../contratos";
import type { Motor } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Copiable } from "../../ui/Copiable";
import { Pestanas } from "../../ui/Pestanas";
import { GUIA, MODELOS_DE_OPENCODE, PROVEEDOR_DE_OPENCODE, type Sistema } from "./guia";
import "./motores.css";

const t = textos.guiaCli;
const SISTEMAS = (["Windows", "Linux"] as const).map((id) => ({ id, nombre: t.sistemas[id] }));
const IAS = Object.keys(GUIA) as Ia[];

/** Cómo instalar cada IA e iniciar sesión. Solo enseña y copia: los comandos los corre la persona. */
export function GuiaCli({ motores, alRevisar }: { motores: Motor[] | null; alRevisar: () => void }) {
  const [sistema, setSistema] = useState<Sistema>(navigator.userAgent.includes("Windows") ? "Windows" : "Linux");
  return (
    <section className="guia-cli">
      <h2>{t.titulo}</h2>
      <p>{t.detalle}</p>
      <Pestanas juntas etiqueta={t.sistema} opciones={SISTEMAS} valor={sistema} alElegir={setSistema} />
      <p>{t.donde[sistema]}</p>
      {IAS.map((ia) => {
        const { pagina, instalar, entrar } = GUIA[ia];
        const nombre = textos.ias[ia];
        const motor = motores?.find((m) => m.ia === ia);
        const nota = t.notas[ia]?.[sistema];
        return (
          <section key={ia} className={`ia-${ia}`} aria-label={nombre}>
            <h3>
              <span className="punto" aria-hidden="true" /> {nombre}
              {motor && <small>{motor.version ? t.instalada(motor.version) : t.sinInstalar}</small>}
            </h3>
            <p>{t.necesita[ia]}</p>
            <ol>
              <li>
                {t.instala}
                <Copiable key={sistema} texto={instalar[sistema]} que={t.comandoDeInstalar(nombre)} />
              </li>
              {entrar ? (
                <li>
                  {t.entra[ia] ?? t.entraPorDefecto}
                  <Copiable texto={entrar} que={t.comandoDeEntrar(nombre)} />
                </li>
              ) : (
                <>
                  <li>
                    {t.sinCuenta}
                    <Copiable texto={MODELOS_DE_OPENCODE} que={t.comandoDeModelos} />
                    <small>{t.sinCuentaCuida}</small>
                  </li>
                  <li>
                    {t.conProveedor}
                    <Copiable texto={PROVEEDOR_DE_OPENCODE} que={t.comandoDeEntrar(nombre)} />
                  </li>
                </>
              )}
            </ol>
            {nota && <p>{nota}</p>}
            <small>{t.pagina}</small>
            <Copiable texto={pagina} que={t.direccion(nombre)} />
          </section>
        );
      })}
      <h3>{t.alAcabar}</h3>
      <p>{t.alAcabarDetalle}</p>
      <Boton onClick={alRevisar}>{textos.proyectos.revisar}</Boton>
    </section>
  );
}
