import { useState } from "react";
import type { Solicitud } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { BloqueGrana, visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Abrir, Ficha, useBanco } from "./Banco";

const t = textos.banco.entrar;

type Props = { puente: Puente; solicitud: Solicitud; sitio: string; propio: boolean; que: string; alNegar: () => void; releer: () => Promise<void> };

/** Una IA pide entrar a un sitio: la persona elige con cuál, o no. La IA no ve ninguna. */
export function Entrar({ puente, solicitud, sitio, propio, que, alNegar, releer }: Props) {
  const { estado, lista, error, hacer } = useBanco(puente);
  const [elegida, setElegida] = useState<string | null>(null);
  const [agrega, setAgrega] = useState(false);
  const [ocupado, setOcupado] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  const suyas = lista.filter((c) => c.sitio === sitio);
  const cual = suyas.find((c) => c.id === elegida)?.id ?? (suyas.length === 1 ? suyas[0]!.id : null);

  async function entrar() {
    if (!cual) return;
    setOcupado(true);
    setFallo(null);
    try {
      await puente.entrarCon(solicitud.id, cual);
      await releer();
    } catch (e) {
      setFallo(explicar(e));
      setOcupado(false);
      if ((e as { tipo?: string }).tipo === "YaNoEspera") await releer();
    }
  }

  return (
    <BloqueGrana
      titulo={t.titulo}
      comando={`${sitio}\n\n${que}`}
      acciones={
        <>
          {estado === "Abierto" && !agrega && (
            <Boton variante="grana" disabled={ocupado || !cual} onClick={() => void entrar()}>
              {t.si}
            </Boton>
          )}
          {estado === "Abierto" && !agrega && <Boton onClick={() => setAgrega(true)}>{t.agregar}</Boton>}
          <Boton disabled={ocupado} onClick={alNegar}>
            {textos.permiso.negar}
          </Boton>
        </>
      }
    >
      <p>{t.detalle}</p>
      {propio && <p>{textos.banco.deEsteEquipo}</p>}
      {estado === "Cerrado" && <Abrir puente={puente} hacer={hacer} />}
      {estado === "SinCrear" && <p>{t.sinCrear}</p>}
      {estado === "Abierto" && suyas.length === 0 && !agrega && <p>{t.ninguna(visible(sitio))}</p>}
      {estado === "Abierto" && !agrega && suyas.length > 0 && (
        <fieldset className="banco-elegir">
          <legend>{t.cual}</legend>
          {suyas.map((c) => (
            <label key={c.id}>
              <input type="radio" name={`entrar-${solicitud.id}`} checked={cual === c.id} onChange={() => setElegida(c.id)} />
              <span>{visible(c.usuario) || textos.banco.sinUsuario}</span>
              {c.nota && <small>{visible(c.nota)}</small>}
            </label>
          ))}
        </fieldset>
      )}
      {estado === "Abierto" && agrega && <Ficha puente={puente} hacer={hacer} sitio={sitio} alAcabar={() => setAgrega(false)} />}
      {(error ?? fallo) && <p role="alert">{error ?? fallo}</p>}
    </BloqueGrana>
  );
}
