import { AppWindow } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import type { Solicitud, VentanaAbierta } from "../../contratos";
import type { Puente } from "../../puente";
import { explicarEscritorio, textos } from "../../textos/es";
import { BloqueGrana, visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import "./escritorio.css";

const t = textos.escritorio.elegir;

type Props = { puente: Puente; solicitud: Solicitud; para: string; alNegar: () => void; releer: () => Promise<void> };

/** Una IA pide una ventana: la persona elige cuál presta, o ninguna. La IA no ve la lista. */
export function ElegirVentana({ puente, solicitud, para, alNegar, releer }: Props) {
  const [ventanas, setVentanas] = useState<VentanaAbierta[] | null>(null);
  const [elegida, setElegida] = useState<number | null>(null);
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const buscar = useCallback(() => {
    void puente.ventanasAbiertas().then(setVentanas, (e) => setError(explicarEscritorio(e)));
  }, [puente]);
  useEffect(buscar, [buscar]);
  const cual = ventanas?.find((v) => v.id === elegida);

  async function prestar() {
    if (!cual) return;
    setOcupado(true);
    setError(null);
    try {
      await puente.prestarVentana(solicitud.id, cual.id);
      await releer();
    } catch (e) {
      setError(explicarEscritorio(e));
      setOcupado(false);
      const { tipo } = e as { tipo?: string };
      if (tipo === "YaNoEspera") await releer();
      if (tipo === "NoEsta") buscar();
    }
  }

  return (
    <BloqueGrana
      titulo={t.titulo}
      comando={para}
      nota={visible(solicitud.motivo)}
      acciones={
        <>
          <Boton variante="grana" disabled={ocupado || !cual} onClick={() => void prestar()}>
            {t.prestar(cual ? visible(cual.app) : "")}
          </Boton>
          <Boton disabled={ocupado} onClick={() => (setError(null), buscar())}>
            {t.buscar}
          </Boton>
          <Boton disabled={ocupado} onClick={alNegar}>
            {textos.permiso.negar}
          </Boton>
        </>
      }
    >
      <p>{t.detalle}</p>
      {ventanas?.length === 0 && <p>{t.ninguna}</p>}
      {ventanas && ventanas.length > 0 && (
        <fieldset className="escritorio-elegir">
          <legend>{t.cual}</legend>
          <div className="escritorio-ventanas">
          {ventanas.map((v) => (
            <label key={v.id}>
              <AppWindow size={24} aria-hidden="true" />
              <input type="radio" name={`ventana-${solicitud.id}`} checked={elegida === v.id} onChange={() => setElegida(v.id)} />
              <strong>{visible(v.app)}</strong>
              <small>{v.con_sesiones ? t.sesiones : visible(v.titulo)}</small>
            </label>
          ))}
          </div>
        </fieldset>
      )}
      {cual?.con_sesiones && <p>{t.conSesiones}</p>}
      {error && <p role="alert">{error}</p>}
    </BloqueGrana>
  );
}
