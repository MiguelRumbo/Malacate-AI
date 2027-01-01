import { useState } from "react";
import type { Envio, Nota } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Imagen } from "../../ui/Imagen";
import "./cambios.css";

const t = textos.notas;

const donde = ({ sobre }: Nota) => (sobre.tipo === "Linea" ? t.linea(visible(sobre.dato.ruta), sobre.dato.numero) : t.elemento(visible(sobre.dato.nombre), visible(sobre.dato.pagina)));

type Props = { puente: Puente; hilo: number; notas: Nota[]; releer: () => Promise<void>; envio: Omit<Envio, "texto"> | null };

/** Las que la persona guardó y todavía no envía. */
export function Notas({ puente, hilo, notas, releer, envio }: Props) {
  const [editando, setEditando] = useState<{ id: number; texto: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [ocupado, setOcupado] = useState(false);
  if (!notas.length) return error ? <p role="alert">{error}</p> : null;

  async function hacer(accion: () => Promise<unknown>) {
    if (ocupado) return;
    setOcupado(true);
    setError(null);
    try {
      await accion();
      setEditando(null);
    } catch (e) {
      setError(explicar(e));
    }
    await releer().catch(() => {});
    setOcupado(false);
  }

  return (
    <section className="notas" aria-label={t.titulo(notas.length)}>
      <h3>{t.titulo(notas.length)}</h3>
      <ul>
        {notas.map((n) => (
          <li key={n.id}>
            <small>{donde(n)}</small>
            {n.sobre.tipo === "Elemento" && n.sobre.dato.imagen !== null && <Imagen entera leer={puente.imagen} id={n.sobre.dato.imagen} nombre={textos.navegador.foto} />}
            {editando?.id === n.id ? (
              <>
                <textarea className="entrada" aria-label={t.campo} rows={3} autoFocus value={editando.texto} onChange={(e) => setEditando({ id: n.id, texto: e.target.value })} />
                <div className="comentario-botones">
                  <Boton onClick={() => setEditando(null)}>{t.cancelar}</Boton>
                  <Boton variante="principal" disabled={!editando.texto.trim()} onClick={() => void hacer(() => puente.cambiarNota(n.id, editando.texto))}>
                    {t.deAcuerdo}
                  </Boton>
                </div>
              </>
            ) : (
              <>
                <p>{n.texto}</p>
                <div className="comentario-botones">
                  <Boton aria-label={`${t.editar}: ${n.texto}`} onClick={() => setEditando({ id: n.id, texto: n.texto })}>
                    {t.editar}
                  </Boton>
                  <Boton aria-label={`${t.quitar}: ${n.texto}`} onClick={() => void hacer(() => puente.quitarNota(n.id))}>
                    {t.quitar}
                  </Boton>
                </div>
              </>
            )}
          </li>
        ))}
      </ul>
      {error && <p role="alert">{error}</p>}
      <Boton variante="principal" disabled={!envio || ocupado} onClick={() => envio && void hacer(() => puente.enviarNotas(hilo, { ...envio, texto: "" }))}>
        {t.enviar(notas.length)}
      </Boton>
      {!envio && <p className="apoyo">{t.sinIa}</p>}
    </section>
  );
}
