import { Gauge, ShieldCheck } from "lucide-react";
import { useState, type ReactNode } from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { textos } from "./textos/es";
import { AccionLinea } from "./ui/AccionLinea";
import { AvisoEstado } from "./ui/AvisoEstado";
import { BloqueGrana } from "./ui/BloqueGrana";
import { Boton } from "./ui/Boton";
import { CajaEscribir } from "./ui/CajaEscribir";
import { MensajePersona } from "./ui/MensajePersona";
import { Menu, type Opcion } from "./ui/Menu";
import { NombreIa } from "./ui/NombreIa";
import { Respuesta } from "./ui/Respuesta";
import { Riel } from "./ui/Riel";
import "./ui/tokens.css";
import "./muestra.css";

const t = textos.muestra;

function Elegir({ etiqueta, opciones, inicial, icono }: { etiqueta: string; opciones: readonly Opcion[]; inicial: string; icono?: ReactNode }) {
  const [valor, setValor] = useState(inicial);
  return <Menu etiqueta={etiqueta} opciones={opciones} valor={valor} alElegir={setValor} icono={icono} haciaArriba />;
}

const controles = (
  <>
    <Elegir etiqueta={t.modelo} opciones={t.modelos} inicial="astra" />
    <Elegir etiqueta={t.esfuerzo} opciones={t.esfuerzos} inicial="Medio" icono={<Gauge size={15} aria-hidden="true" />} />
    <Elegir etiqueta={t.modo} opciones={t.modos} inicial="Auto" icono={<ShieldCheck size={15} aria-hidden="true" />} />
  </>
);

const nada = () => {};

const raiz = createRoot(document.getElementById("raiz")!);
const hoja = (
  <main>
    <h1>{t.titulo}</h1>

    <h2>{t.botones}</h2>
    <div className="fila">
      <Boton variante="principal">{t.principal}</Boton>
      <Boton>{t.secundario}</Boton>
      <Boton variante="grana">{t.grana}</Boton>
      <Boton variante="principal" disabled>{t.apagado}</Boton>
      <Boton disabled>{t.apagado}</Boton>
    </div>

    <h2>{t.hilo}</h2>
    <div>
      <Riel ia="Claude">
        <MensajePersona texto={t.pedido} />
        <NombreIa ia="Claude" detalle="Opus 5.6" />
        <Respuesta texto={t.respuesta} />
        <AccionLinea que={t.accion} bien salida={t.salida} />
        <AccionLinea que={t.accionMal} bien={false} salida={t.salidaLarga} />
      </Riel>
      <Riel ia="Codex" trabajando>
        <NombreIa ia="Codex" detalle="GPT-6.3 Astra" />
        <AccionLinea que={t.accion} bien={null} salida="" />
        <BloqueGrana
          titulo={t.permiso}
          comando={t.comando}
          nota={t.nota}
          acciones={
            <>
              <Boton variante="grana">{t.grana}</Boton>
              <Boton>{t.negar}</Boton>
            </>
          }
        >
          {t.permisoDetalle}
        </BloqueGrana>
        <MensajePersona texto={t.enCola} pie={<Boton>{t.noEnviar}</Boton>} />
      </Riel>
      <Riel ia="Antigravity">
        <NombreIa ia="Antigravity" />
      </Riel>
    </div>

    <h2>{t.caja}</h2>
    <CajaEscribir alEnviar={nada} trabajando={false} alDetener={nada} controles={controles} />
    <CajaEscribir alEnviar={nada} trabajando alDetener={nada} controles={controles} estado={t.trabajando} />
    <CajaEscribir alEnviar={nada} trabajando={false} alDetener={nada} controles={controles} estado={t.enPausa} />

    <h2>{t.avisos}</h2>
    <AvisoEstado
      {...t.aviso}
      ia="Claude"
      acciones={
        <>
          <Boton variante="principal">{t.principal}</Boton>
          <Boton>{t.secundario}</Boton>
        </>
      }
    />

    <h2>{t.menus}</h2>
    <div className="fila" data-menus>
      <Elegir etiqueta={t.modelo} opciones={t.modelos} inicial="astra" />
    </div>
  </main>
);
// Se dibuja de una vez para que la captura ya lo encuentre.
flushSync(() => raiz.render(hoja));

// `muestra.html?abrir` deja abiertos el último menú y la salida larga, para las capturas.
if (location.search.includes("abrir")) {
  document.querySelectorAll("details")[1]?.setAttribute("open", "");
  flushSync(() => document.querySelector<HTMLButtonElement>("[data-menus] button")?.click());
}
