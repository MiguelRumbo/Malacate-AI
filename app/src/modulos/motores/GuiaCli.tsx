import { ArrowLeft, Check, ChevronRight } from "lucide-react";
import { useState } from "react";
import type { Ia } from "../../contratos";
import type { Motor } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Copiable } from "../../ui/Copiable";
import { Pantalla } from "../../ui/Pantalla";
import { Pestanas } from "../../ui/Pestanas";
import { Tarjeta } from "../../ui/Tarjeta";
import { usable } from "./eleccion";
import { GUIA, MODELOS_DE_OPENCODE, PROVEEDOR_DE_OPENCODE, type Sistema } from "./guia";
import "./motores.css";

const t = textos.guiaCli;
const SISTEMAS = (["Windows", "Linux"] as const).map((id) => ({ id, nombre: t.sistemas[id] }));
const IAS = Object.keys(GUIA) as Ia[];

/** Cómo instalar cada IA e iniciar sesión. Solo enseña y copia: los comandos los corre la persona. */
export function GuiaCli({ motores, empieza, alRevisar, alVolver }: { motores: Motor[] | null; empieza: Ia | null; alRevisar: () => void; alVolver: () => void }) {
  const [sistema, setSistema] = useState<Sistema>(navigator.userAgent.includes("Windows") ? "Windows" : "Linux");
  const de = (ia: Ia) => motores?.find((m) => m.ia === ia);
  const lista = (ia: Ia) => !!de(ia) && usable(de(ia)!) && !de(ia)!.problema;
  const [elegida, setElegida] = useState<Ia | null>(empieza);
  const ia = elegida ?? (motores && IAS.find((x) => !lista(x))) ?? IAS[0]!;
  const nombre = textos.ias[ia];
  const estado = (x: Ia) => (!motores ? t.mirando : !de(x)?.version ? t.sinInstalar : lista(x) ? t.lista : (de(x)!.problema ?? t.faltaEntrar));
  const { pagina, instalar, entrar } = GUIA[ia];
  const nota = t.notas[ia]?.[sistema];
  const paso = (n: number, que: string) => <h3>{t.paso(n, que)}</h3>;
  return (
    <Pantalla
      sobre={textos.motores.tusIas}
      dato={!motores ? textos.motores.revisando : lista(ia) ? t.estaLista(nombre) : de(ia)?.version ? t.faltaAbrir(nombre) : t.falta(nombre)}
      detalle={t.tuLosCorres}
      acciones={
        <>
          <Boton onClick={alVolver}>
            <ArrowLeft size={16} aria-hidden="true" /> {textos.ajustes.volver}
          </Boton>
          <Boton variante="principal" disabled={!motores} onClick={alRevisar}>
            <Check size={16} aria-hidden="true" /> {t.yaLaInstale}
          </Boton>
        </>
      }
    >
      <div className="lado-a-lado siempre guia-cli">
        <Tarjeta titulo={textos.motores.tusIas}>
          <ul className="lista">
            {IAS.map((x) => (
              <li key={x} className={`ia-${x}`}>
                <button type="button" className="renglon guia-ia" aria-current={x === ia ? "true" : undefined} onClick={() => setElegida(x)}>
                  <span className="punto" aria-hidden="true" />
                  <span>{textos.ias[x]}</span>
                  <small>{estado(x)}</small>
                  <ChevronRight size={16} aria-hidden="true" />
                </button>
              </li>
            ))}
          </ul>
        </Tarjeta>
        <Tarjeta key={ia} vidrio="denso" titulo={nombre} nota={t.necesita[ia]} aparte={<Pestanas juntas etiqueta={t.sistema} opciones={SISTEMAS} valor={sistema} alElegir={setSistema} />}>
          {paso(1, t.instala)}
          <small>{t.donde[sistema]}</small>
          <Copiable key={sistema} texto={instalar[sistema]} que={t.comandoDeInstalar(nombre)} />
          {entrar ? (
            <>
              {paso(2, t.entra[ia] ?? t.entraPorDefecto)}
              <small>{t.entraDetalle}</small>
              <Copiable texto={entrar} que={t.comandoDeEntrar(nombre)} />
            </>
          ) : (
            <>
              {paso(2, t.sinCuenta)}
              <small>{t.sinCuentaCuida}</small>
              <Copiable texto={MODELOS_DE_OPENCODE} que={t.comandoDeModelos} />
              {paso(3, t.conProveedor)}
              <Copiable texto={PROVEEDOR_DE_OPENCODE} que={t.comandoDeEntrar(nombre)} />
            </>
          )}
          {nota && <p>{nota}</p>}
          {paso(entrar ? 3 : 4, t.alAcabar)}
          <small>{t.alAcabarDetalle}</small>
          <div className="guia-pagina">
            <span className="apoyo">{t.pagina}</span>
            <Copiable texto={pagina} que={t.direccion(nombre)} />
          </div>
        </Tarjeta>
      </div>
    </Pantalla>
  );
}
