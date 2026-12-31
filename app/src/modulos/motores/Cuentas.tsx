import { useCallback, useEffect, useRef, useState } from "react";
import type { Cuenta, Ia } from "../../contratos";
import type { Entrando, Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { visible } from "../../ui/BloqueGrana";

const t = textos.motores.cuentas;
const CADA = 700;

type Props = {
  puente: Puente;
  ia: Ia;
  /** Ya hay sesión: hay modelos y cuota nuevos que leer. */
  alEntrar: () => void;
};

export function Cuentas({ puente, ia, alEntrar }: Props) {
  const [cuentas, setCuentas] = useState<Cuenta[] | null>(null);
  const [fallo, setFallo] = useState<string | null>(null);
  const [curso, setCurso] = useState<Entrando | null>(null);
  const [copiado, setCopiado] = useState(false);
  const avisar = useRef(alEntrar);
  avisar.current = alEntrar;

  const leer = useCallback(
    () => puente.cuentas(ia).then((c) => (setCuentas(c), setFallo(null)), (e) => setFallo(String(e))),
    [puente, ia],
  );
  const mirar = useCallback(async () => {
    const ahora = await puente.entrando();
    setCurso(ahora?.ia === ia ? ahora : null);
  }, [puente, ia]);

  useEffect(() => {
    void leer();
    // Se pudo salir de esta pantalla con una a medias.
    void mirar();
  }, [leer, mirar]);

  const paso = curso?.paso.tipo;
  const sigue = paso === "Preparando" || paso === "Pagina" || paso === "SuPagina";
  useEffect(() => {
    if (paso === "Dentro") {
      void leer();
      avisar.current();
    }
    if (!sigue) return;
    const reloj = setInterval(() => void mirar(), CADA);
    return () => clearInterval(reloj);
  }, [paso, sigue, mirar, leer]);

  async function entrar(cuenta: Cuenta) {
    setCopiado(false);
    setFallo(null);
    try {
      await puente.entrar(ia, cuenta.id);
      await mirar();
    } catch (e) {
      setFallo(String(e));
    }
  }

  async function dejar() {
    await puente.cancelarEntrada();
    setCurso(null);
  }

  if (fallo) return <p className="agotada">{t.sinLeer(visible(fallo))}</p>;
  if (!cuentas) return <p className="medidor-nota">{t.revisando}</p>;
  return (
    <ul className="cuentas" aria-label={t.etiqueta(textos.ias[ia])}>
      {cuentas.map((c) => {
        const suya = curso?.cuenta === c.id ? curso.paso : null;
        return (
          <li key={c.id}>
            <span>
              {c.nombre}
              <small>{c.dentro === null ? t.noSeSabe : c.dentro ? (c.plan ? t.conPlan(c.plan) : t.dentro) : t.fuera}</small>
            </span>
            {c.como.tipo === "Boton" && !(suya && sigue) && (
              <Boton onClick={() => void entrar(c)} aria-label={(c.dentro ? t.otraDe : t.entrarCon)(c.nombre)}>
                {c.dentro ? t.otra : t.entrar}
              </Boton>
            )}
            {c.como.tipo === "Comando" && !c.dentro && (
              <p>
                {t.comando} <code>{c.como.dato}</code>. {t.porque[ia]}
              </p>
            )}
            {suya && (
              <div role="status" className="cuentas-paso">
                {suya.tipo === "Preparando" && <p>{t.preparando}</p>}
                {suya.tipo === "SuPagina" && <p>{t.termina(c.nombre)}</p>}
                {suya.tipo === "Pagina" && (
                  <>
                    <p>{t.termina(c.nombre)}</p>
                    {suya.dato.codigo && (
                      <p>
                        {t.codigo} <code className="cuentas-codigo">{suya.dato.codigo}</code>
                      </p>
                    )}
                  </>
                )}
                {suya.tipo === "Dentro" && <p>{t.listo(c.nombre)}</p>}
                {suya.tipo === "Fallo" && <p className="agotada">{t.fallo(visible(suya.dato))}</p>}
                {sigue && (
                  <div className="cuentas-botones">
                    {suya.tipo === "Pagina" && suya.dato.codigo && (
                      <Boton onClick={() => void navigator.clipboard.writeText(suya.dato.codigo!).then(() => setCopiado(true), () => {})}>
                        {copiado ? t.copiado : t.copiar}
                      </Boton>
                    )}
                    {suya.tipo === "Pagina" && <Boton onClick={() => void puente.abrirEntrada().catch((e) => setFallo(String(e)))}>{t.abrir}</Boton>}
                    <Boton onClick={() => void dejar()}>{t.cancelar}</Boton>
                  </div>
                )}
              </div>
            )}
          </li>
        );
      })}
    </ul>
  );
}
