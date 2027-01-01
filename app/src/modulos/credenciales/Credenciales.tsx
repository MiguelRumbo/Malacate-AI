import { KeyRound, Lock, Plus } from "lucide-react";
import { useState, type FormEvent } from "react";
import type { Puente } from "../../puente";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import { visible } from "../../ui/BloqueGrana";
import { Mas } from "../../ui/Mas";
import { Pantalla, type Marco } from "../../ui/Pantalla";
import { Renglon, Tarjeta } from "../../ui/Tarjeta";
import { Abrir, Clave, Ficha, useBanco } from "./Banco";

const t = textos.banco;
type Abierta = { que: "nueva" | "maestra" | "olvidada" } | { que: "editar" | "borrar"; id: string } | null;

/** La parte de Ajustes donde la persona guarda sus contraseñas. */
export function Credenciales({ puente, marco }: { puente: Puente; marco: Marco }) {
  const { estado, lista, error, hacer } = useBanco(puente);
  const [abierta, setAbierta] = useState<Abierta>(null);
  const cerrar = () => setAbierta(null);
  const editada = abierta?.que === "editar" ? lista.find((c) => c.id === abierta.id) : undefined;
  const aLado = estado === "Abierto" && (abierta?.que === "nueva" || abierta?.que === "maestra" || !!editada);
  return (
    <Pantalla
      {...marco}
      dato={estado === "Abierto" ? t.cuantas(lista.length) : estado === "Cerrado" ? t.estaCerrado : estado === "SinCrear" ? t.sinBanco : t.titulo}
      detalle={t.detalle}
      acciones={
        estado === "Abierto" && (
          <>
            <Mas grupos={[[{ id: "maestra", nombre: t.cambiarMaestra, icono: KeyRound, alElegir: () => setAbierta({ que: "maestra" }) }]]} />
            <Boton variante="principal" onClick={() => setAbierta({ que: "nueva" })}>
              <Plus size={16} aria-hidden="true" /> {t.agregarCorto}
            </Boton>
          </>
        )
      }
    >
      <div className={aLado ? "lado-a-lado banco" : "banco"}>
        <Tarjeta
          vidrio={estado === "Abierto" ? "medio" : "denso"}
          titulo={estado === "Abierto" ? t.guardadas : estado === "Cerrado" ? t.abrelo : estado === "SinCrear" ? t.elige : undefined}
          aparte={
            estado === "Abierto" && (
              <Boton onClick={() => void hacer(() => puente.cerrarBanco()).then(cerrar)}>
                <Lock size={16} aria-hidden="true" /> {t.cerrar}
              </Boton>
            )
          }
        >
          {error && <p role="alert">{error}</p>}
          {estado === "SinCrear" && <Maestra boton={t.crear} alGuardar={(_, nueva) => hacer(() => puente.crearBanco(nueva))} />}
          {estado === "Cerrado" && (
            <>
              <Abrir puente={puente} hacer={hacer} />
              {abierta?.que === "olvidada" ? (
                <Seguro pregunta={t.olvidadaPregunta} detalle={t.olvidadaDetalle} si={t.olvidadaSi} alNo={cerrar} alSi={() => void hacer(() => puente.borrarBanco()).then(cerrar)} />
              ) : (
                <button type="button" className="enlace" onClick={() => setAbierta({ que: "olvidada" })}>
                  {t.olvidada}
                </button>
              )}
            </>
          )}
          {estado === "Abierto" &&
            (lista.length === 0 ? (
              <p className="apoyo">{t.vacio}</p>
            ) : (
              <ul className="lista">
                {lista.map((c) => (
                  <li key={c.id}>
                    <Renglon
                      icono={
                        <span className="icono">
                          <KeyRound size={16} aria-hidden="true" />
                        </span>
                      }
                      nombre={visible(c.sitio)}
                      detalle={[visible(c.usuario) || t.sinUsuario, visible(c.nota)].filter(Boolean).join(". ")}
                    >
                      <Mas
                        etiqueta={t.de(textos.menus.mas, c.sitio, c.usuario)}
                        grupos={[
                          [
                            { id: "editar", nombre: t.editar, alElegir: () => setAbierta({ que: "editar", id: c.id }) },
                            { id: "borrar", nombre: t.borrar, alElegir: () => setAbierta({ que: "borrar", id: c.id }) },
                          ],
                        ]}
                      />
                    </Renglon>
                    {abierta?.que === "borrar" && abierta.id === c.id && (
                      <Seguro pregunta={t.borrarPregunta(c.sitio)} detalle={t.borrarDetalle} si={t.borrarSi} alNo={cerrar} alSi={() => void hacer(() => puente.borrarCredencial(c.id)).then(cerrar)} />
                    )}
                  </li>
                ))}
              </ul>
            ))}
          <p className="apoyo banco-nota">{t.limites}</p>
        </Tarjeta>
        {aLado && (
          <Tarjeta vidrio="denso" titulo={abierta?.que === "nueva" ? t.agregar : abierta?.que === "maestra" ? t.cambiarMaestra : t.editar}>
            {abierta?.que === "nueva" && <Ficha puente={puente} hacer={hacer} alAcabar={cerrar} />}
            {editada && <Ficha key={editada.id} puente={puente} hacer={hacer} una={editada} alAcabar={cerrar} />}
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
          </Tarjeta>
        )}
      </div>
    </Pantalla>
  );
}

function Seguro({ pregunta, detalle, si, alSi, alNo }: { pregunta: string; detalle: string; si: string; alSi: () => void; alNo: () => void }) {
  return (
    <div role="alertdialog" className="casilla pregunta-seguro" aria-label={pregunta}>
      <strong>{pregunta}</strong>
      <p>{detalle}</p>
      <div>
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
      <p className="apoyo">{t.maestraConsejo}</p>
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
