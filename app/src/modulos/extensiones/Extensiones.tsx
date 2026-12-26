import { Container, Database, type LucideIcon } from "lucide-react";
import { useEffect, useState } from "react";
import type { Ajustes, EstadoExtension, Extension } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { Interruptor } from "../../ui/Interruptor";
import "./Extensiones.css";

const t = textos.extensiones;
export const ICONOS: Record<Extension, LucideIcon> = { Docker: Container, Bases: Database };

const PROPIAS = {
  capacidades: textos.ajustes.capacidades,
  ayudantes: textos.ajustes.ayudantes,
  comparar: textos.ajustes.comparar,
  pipelines: textos.ajustes.pipelines,
  agenda: textos.ajustes.agenda,
  terminal: textos.ajustes.terminal,
  vista: textos.ajustes.vista,
  navegador: textos.ajustes.navegador,
  escritorio: textos.ajustes.escritorio,
  github: textos.ajustes.github,
  nube: textos.ajustes.nube,
} satisfies Partial<Record<keyof Ajustes, string>>;

type Props = {
  puente: Puente;
  lista: EstadoExtension[];
  alCambiar: (lista: EstadoExtension[]) => void;
  alAjustar: (ajustes: Ajustes) => void;
  alAbrir: (cual: Extension) => void;
};

export function Extensiones({ puente, lista, alCambiar, alAjustar, alAbrir }: Props) {
  const [ajustes, setAjustes] = useState<Ajustes | null>(null);
  const [ocupada, setOcupada] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let vivo = true;
    void puente.ajustes().then((a) => vivo && setAjustes(a), (e) => vivo && setError(explicar(e)));
    return () => void (vivo = false);
  }, [puente]);

  async function hacer(que: () => Promise<void>) {
    setOcupada(true);
    setError(null);
    await que().catch((e) => setError(explicar(e)));
    setOcupada(false);
  }

  const poner = (cual: Extension, encendida: boolean) =>
    hacer(async () => {
      await puente.ponerExtension(cual, encendida);
      alCambiar(await puente.extensiones());
    });

  const ajustar = (nuevos: Ajustes) =>
    hacer(async () => {
      await puente.cambiarAjustes(nuevos);
      setAjustes(nuevos);
      alAjustar(nuevos);
    });

  return (
    <section className="extensiones">
      <h1>{t.titulo}</h1>
      <p>{t.detalle}</p>
      {error && <p role="alert">{error}</p>}
      <ul>
        {lista.map(({ cual, encendida }) => {
          const Icono = ICONOS[cual];
          return (
            <li key={cual}>
              <Icono size={20} aria-hidden="true" />
              <div>
                <h3>{t.nombres[cual]}</h3>
                <p>{t.para[cual]}</p>
                <small>{t.necesita[cual]}</small>
              </div>
              {encendida && (
                <Boton aria-label={`${t.abrir} ${t.nombres[cual]}`} onClick={() => alAbrir(cual)}>
                  {t.abrir}
                </Boton>
              )}
              <Interruptor etiqueta={t.prender(t.nombres[cual])} encendido={encendida} disabled={ocupada} alCambiar={() => void poner(cual, !encendida)} />
            </li>
          );
        })}
      </ul>
      {ajustes && (
        <>
          <h2>{t.propias}</h2>
          <p>{t.propiasDetalle}</p>
          <ul className="extensiones-propias">
            {(Object.keys(PROPIAS) as (keyof typeof PROPIAS)[]).map((clave) => (
              <li key={clave}>
                <span>{PROPIAS[clave]}</span>
                <Interruptor etiqueta={PROPIAS[clave]} encendido={ajustes[clave]} disabled={ocupada} alCambiar={() => void ajustar({ ...ajustes, [clave]: !ajustes[clave] })} />
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  );
}
