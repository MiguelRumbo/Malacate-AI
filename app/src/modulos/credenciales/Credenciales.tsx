import { useState, type FormEvent } from "react";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { visible } from "../../ui/BloqueGrana";
import { Abrir, Clave, Ficha, useBanco } from "./Banco";

const t = textos.banco;
type Abierta = { que: "nueva" | "maestra" | "olvidada" } | { que: "editar" | "borrar"; id: string } | null;

/** La parte de Ajustes donde la persona guarda sus contraseñas. */
export function Credenciales({ puente }: { puente: Puente }) {
  const { estado, lista, error, hacer } = useBanco(puente);
  const [abierta, setAbierta] = useState<Abierta>(null);
  const cerrar = () => setAbierta(null);
  return (
    <section className="banco">
      <h2>{t.titulo}</h2>
      <p>{t.detalle}</p>
      {error && <p role="alert">{error}</p>}
      {estado === "SinCrear" && <Maestra boton={t.crear} alGuardar={(_, nueva) => hacer(() => puente.crearBanco(nueva))} />}
      {estado === "Cerrado" && (
        <>
          <Abrir puente={puente} hacer={hacer} />
          {abierta?.que === "olvidada" ? (
            <Seguro pregunta={t.olvidadaPregunta} detalle={t.olvidadaDetalle} si={t.olvidadaSi} alNo={cerrar} alSi={() => void hacer(() => puente.borrarBanco()).then(cerrar)} />
          ) : (
            <Boton onClick={() => setAbierta({ que: "olvidada" })}>{t.olvidada}</Boton>
          )}
        </>
      )}
      {estado === "Abierto" && (
        <>
          <div className="banco-botones">
            <Boton onClick={() => setAbierta({ que: "nueva" })}>{t.agregar}</Boton>
            <Boton onClick={() => setAbierta({ que: "maestra" })}>{t.cambiarMaestra}</Boton>
            <Boton onClick={() => void hacer(() => puente.cerrarBanco()).then(cerrar)}>{t.cerrar}</Boton>
          </div>
          {abierta?.que === "nueva" && <Ficha puente={puente} hacer={hacer} alAcabar={cerrar} />}
          {abierta?.que === "maestra" && (
            <Maestra
              cambia
              boton={t.cambiarMaestra}
              alCancelar={cerrar}
              alGuardar={async (vieja, nueva) => {
                const bien = await hacer(() => puente.cambiarMaestra(vieja, nueva));
                if (bien) cerrar();
                return bien;
              }}
            />
          )}
          {lista.length === 0 ? (
            <p>{t.vacio}</p>
          ) : (
            <ul>
              {lista.map((c) => (
                <li key={c.id}>
                  <div>
                    <strong>{visible(c.sitio)}</strong>
                    <span>{visible(c.usuario) || t.sinUsuario}</span>
                    {c.nota && <span>{visible(c.nota)}</span>}
                  </div>
                  <span className="banco-botones">
                    <Boton aria-label={t.de(t.editar, c.sitio, c.usuario)} onClick={() => setAbierta({ que: "editar", id: c.id })}>
                      {t.editar}
                    </Boton>
                    <Boton aria-label={t.de(t.borrar, c.sitio, c.usuario)} onClick={() => setAbierta({ que: "borrar", id: c.id })}>
                      {t.borrar}
                    </Boton>
                  </span>
                  {abierta?.que === "editar" && abierta.id === c.id && <Ficha key={c.id} puente={puente} hacer={hacer} una={c} alAcabar={cerrar} />}
                  {abierta?.que === "borrar" && abierta.id === c.id && (
                    <Seguro
                      pregunta={t.borrarPregunta(c.sitio)}
                      detalle={t.borrarDetalle}
                      si={t.borrarSi}
                      alNo={cerrar}
                      alSi={() => void hacer(() => puente.borrarCredencial(c.id)).then(cerrar)}
                    />
                  )}
                </li>
              ))}
            </ul>
          )}
        </>
      )}
      <p>{t.limites}</p>
    </section>
  );
}

function Seguro({ pregunta, detalle, si, alSi, alNo }: { pregunta: string; detalle: string; si: string; alSi: () => void; alNo: () => void }) {
  return (
    <div role="alertdialog" className="banco-seguro" aria-label={pregunta}>
      <strong>{pregunta}</strong>
      <p>{detalle}</p>
      <div className="banco-botones">
        <Boton variante="grana" onClick={alSi}>
          {si}
        </Boton>
        <Boton autoFocus onClick={alNo}>
          {t.no}
        </Boton>
      </div>
    </div>
  );
}

/** Se escribe dos veces: si sale mal, lo guardado se pierde. */
function Maestra({ cambia, boton, alGuardar, alCancelar }: { cambia?: boolean; boton: string; alGuardar: (vieja: string, nueva: string) => Promise<boolean>; alCancelar?: () => void }) {
  const [vieja, setVieja] = useState("");
  const [una, setUna] = useState("");
  const [otra, setOtra] = useState("");
  const [ocupado, setOcupado] = useState(false);
  const distintas = otra !== "" && una !== otra;
  async function guardar(e: FormEvent) {
    e.preventDefault();
    setOcupado(true);
    const bien = await alGuardar(vieja, una);
    setOcupado(false);
    if (bien) [setVieja, setUna, setOtra].forEach((poner) => poner(""));
  }
  return (
    <form className="banco-forma" onSubmit={(e) => void guardar(e)}>
      <p>{t.maestraConsejo}</p>
      {cambia && <Clave etiqueta={t.maestraVieja} valor={vieja} alCambiar={setVieja} />}
      <Clave etiqueta={cambia ? t.maestraNueva : t.maestra} valor={una} alCambiar={setUna} />
      <Clave etiqueta={t.maestraOtra} valor={otra} alCambiar={setOtra} />
      {distintas && <p role="status">{t.distintas}</p>}
      <div className="banco-botones">
        <Boton type="submit" variante="principal" disabled={ocupado || [...una].length < 12 || una !== otra || (cambia && !vieja)}>
          {boton}
        </Boton>
        {alCancelar && <Boton onClick={alCancelar}>{t.cancelar}</Boton>}
      </div>
    </form>
  );
}
