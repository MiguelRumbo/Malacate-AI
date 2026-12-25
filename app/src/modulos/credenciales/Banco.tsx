import { useCallback, useEffect, useId, useState, type FormEvent } from "react";
import type { Credencial, EstadoBanco } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";
import "../../ui/Campo.css";
import "./credenciales.css";

const t = textos.banco;

/** Una contraseña que se teclea. Se borra de la caja en cuanto se usa. */
export function Clave({ etiqueta, valor, alCambiar, foco }: { etiqueta: string; valor: string; alCambiar: (v: string) => void; foco?: boolean }) {
  const id = useId();
  return (
    <div className="campo">
      <label htmlFor={id}>{etiqueta}</label>
      <input id={id} type="password" autoComplete="off" spellCheck={false} autoFocus={foco} value={valor} onChange={(e) => alCambiar(e.target.value)} />
    </div>
  );
}

/** Qué hay en el banco, y volver a mirarlo: se cierra solo sin avisar. */
export function useBanco(puente: Puente) {
  const [estado, setEstado] = useState<EstadoBanco | null>(null);
  const [lista, setLista] = useState<Credencial[]>([]);
  const [error, setError] = useState<string | null>(null);

  const leer = useCallback(async () => {
    try {
      const como = await puente.banco();
      setLista(como === "Abierto" ? await puente.credenciales() : []);
      setEstado(como);
    } catch (e) {
      setError(explicar(e));
    }
  }, [puente]);

  useEffect(() => {
    void leer();
    let antes: EstadoBanco | null = null;
    const cada = setInterval(() => {
      // Mirar cómo está no cuenta como usarlo; pedir la lista, sí. Por eso solo se lee si cambió.
      void puente.banco().then(
        (como) => {
          if (antes !== null && antes !== como) void leer();
          antes = como;
        },
        () => undefined,
      );
    }, 5000);
    return () => clearInterval(cada);
  }, [leer, puente]);

  /** `true`: salió bien. */
  const hacer = useCallback(
    async (que: () => Promise<unknown>) => {
      setError(null);
      let bien = true;
      try {
        await que();
      } catch (e) {
        setError(explicar(e));
        bien = false;
      }
      await leer();
      return bien;
    },
    [leer],
  );
  return { estado, lista, error, hacer };
}

type Hacer = ReturnType<typeof useBanco>["hacer"];

export function Abrir({ puente, hacer }: { puente: Puente; hacer: Hacer }) {
  const [maestra, setMaestra] = useState("");
  const [ocupado, setOcupado] = useState(false);
  async function abrir(e: FormEvent) {
    e.preventDefault();
    const suya = maestra;
    setMaestra("");
    setOcupado(true);
    await hacer(() => puente.abrirBanco(suya));
    setOcupado(false);
  }
  return (
    <form className="banco-forma" onSubmit={(e) => void abrir(e)}>
      <Clave etiqueta={t.maestra} valor={maestra} alCambiar={setMaestra} />
      <Boton type="submit" disabled={ocupado || !maestra}>
        {ocupado ? t.abriendo : t.abrir}
      </Boton>
    </form>
  );
}

/** `sitio` fijo: se agrega para la página que lo pide. */
export function Ficha({ puente, hacer, una, sitio: fijo, alAcabar }: { puente: Puente; hacer: Hacer; una?: Credencial; sitio?: string; alAcabar: () => void }) {
  const id = useId();
  const [sitio, setSitio] = useState(fijo ?? una?.sitio ?? "");
  const [usuario, setUsuario] = useState(una?.usuario ?? "");
  const [nota, setNota] = useState(una?.nota ?? "");
  const [clave, setClave] = useState("");
  // Solo para avisar: quien decide qué sitio es no es la pantalla.
  const propio = /^(https?:\/\/)?(localhost|127\.0\.0\.1|\[::1\]|\d+$)/i.test(sitio.trim());
  const cambioDeSitio = una !== undefined && sitio.trim() !== una.sitio;

  async function guardar(e: FormEvent) {
    e.preventDefault();
    if (await hacer(() => puente.guardarCredencial({ id: una?.id ?? null, sitio, usuario, nota, clave: clave || null }))) {
      setClave("");
      alAcabar();
    }
  }
  return (
    <form className="banco-forma" onSubmit={(e) => void guardar(e)}>
      {fijo ? (
        <p>{t.paraSitio(fijo)}</p>
      ) : (
        <div className="campo">
          <label htmlFor={`${id}s`}>{t.sitio}</label>
          <input id={`${id}s`} type="text" autoComplete="off" spellCheck={false} placeholder={t.sitioEjemplo} value={sitio} onChange={(e) => setSitio(e.target.value)} />
        </div>
      )}
      {propio && !fijo && <p>{t.deEsteEquipo}</p>}
      <div className="campo">
        <label htmlFor={`${id}u`}>{t.usuario}</label>
        <input id={`${id}u`} type="text" autoComplete="off" spellCheck={false} value={usuario} onChange={(e) => setUsuario(e.target.value)} />
      </div>
      <Clave etiqueta={una && !cambioDeSitio ? t.claveIgual : t.clave} valor={clave} alCambiar={setClave} />
      {!fijo && (
        <div className="campo">
          <label htmlFor={`${id}n`}>{t.nota}</label>
          <input id={`${id}n`} type="text" autoComplete="off" value={nota} onChange={(e) => setNota(e.target.value)} />
        </div>
      )}
      <div className="banco-botones">
        <Boton type="submit" variante="principal" disabled={!sitio.trim() || (!clave && (!una || cambioDeSitio))}>
          {t.guardar}
        </Boton>
        <Boton onClick={alAcabar}>{t.cancelar}</Boton>
      </div>
    </form>
  );
}
