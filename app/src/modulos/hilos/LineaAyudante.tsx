import { useContext } from "react";
import type { Contenido } from "../../contratos";
import { textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Trato } from "./trato";

const t = textos.equipo;

export function LineaAyudante({ hilo, titulo, tarea, por_que }: Extract<Contenido, { tipo: "Ayudante" }>["dato"]) {
  const trato = useContext(Trato);
  return (
    <p className="hilo-nota hilo-ayudante">
      <span>
        {t.pidio(visible(titulo))} {textos.tareas[tarea]} · {visible(por_que)}
      </span>
      <Boton aria-label={t.ver(visible(titulo))} onClick={() => trato?.alVer(hilo)}>
        {t.abrir}
      </Boton>
    </p>
  );
}
