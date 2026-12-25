import { ArrowLeft, ChevronDown, ChevronRight, FileText, Folder, Search } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import type { Cambio, Detalle } from "../../contratos";
import type { Puente } from "../../puente";
import { explicar, textos } from "../../textos/es";
import { visible } from "../../ui/BloqueGrana";
import { Boton } from "../../ui/Boton";
import { Codigo, useAjuste } from "../../ui/Codigo";
import { Cuenta } from "../../ui/Cuenta";
import "./cambios.css";

const t = textos.archivosHilo;
const A_LA_VISTA = 300;

type Rama = { carpetas: Map<string, Rama>; archivos: string[] };

function arbol(rutas: string[]): Rama {
  const raiz: Rama = { carpetas: new Map(), archivos: [] };
  for (const ruta of rutas) {
    const partes = ruta.split("/");
    let rama = raiz;
    for (const parte of partes.slice(0, -1)) {
      let hija = rama.carpetas.get(parte);
      if (!hija) rama.carpetas.set(parte, (hija = { carpetas: new Map(), archivos: [] }));
      rama = hija;
    }
    rama.archivos.push(ruta);
  }
  return raiz;
}

/** Los archivos de la copia, solo para leer. Se usa con `key` del hilo. */
export function ArchivosHilo({ puente, hilo, cambios, version }: { puente: Puente; hilo: number; cambios: Cambio[]; version: number }) {
  const [rutas, setRutas] = useState<string[] | null>(null);
  const [sinGit, setSinGit] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [busca, setBusca] = useState("");
  const [abiertas, setAbiertas] = useState<Set<string>>(new Set());
  const [abierto, setAbierto] = useState<{ ruta: string; datos: Detalle | null } | null>(null);
  const { ajustar, boton } = useAjuste();
  const suyos = useMemo(() => new Map(cambios.map((c) => [c.ruta, c])), [cambios]);
  const raiz = useMemo(() => arbol(rutas ?? []), [rutas]);

  useEffect(() => {
    let vivo = true;
    puente.archivos(hilo).then(
      (lista) => {
        if (!vivo) return;
        setSinGit(lista === null);
        setRutas(lista ?? []);
        setError(null);
      },
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente, hilo, version]);

  const ruta = abierto?.ruta;
  useEffect(() => {
    if (ruta === undefined) return;
    let vivo = true;
    setError(null);
    puente.archivo(hilo, ruta).then(
      (datos) => vivo && setAbierto({ ruta, datos }),
      (e) => vivo && setError(explicar(e)),
    );
    return () => void (vivo = false);
  }, [puente, hilo, ruta, version]);

  const archivo = (suya: string, nombre: string, nivel: number) => (
    <li key={suya}>
      <button type="button" style={{ paddingLeft: 8 + nivel * 16 }} title={visible(suya)} onClick={() => setAbierto({ ruta: suya, datos: null })}>
        <span className="arbol-hueco" />
        <FileText size={15} aria-hidden="true" />
        <code>{visible(nombre)}</code>
        {suyos.has(suya) && <Cuenta {...suyos.get(suya)!} />}
      </button>
    </li>
  );

  function dibujar(rama: Rama, base: string, nivel: number) {
    return (
      <>
        {[...rama.carpetas].map(([nombre, hija]) => {
          const suya = `${base}${nombre}/`;
          const abierta = abiertas.has(suya);
          const Flecha = abierta ? ChevronDown : ChevronRight;
          return (
            <li key={suya}>
              <button
                type="button"
                aria-expanded={abierta}
                style={{ paddingLeft: 8 + nivel * 16 }}
                onClick={() => setAbiertas((a) => (a.has(suya) ? new Set([...a].filter((x) => x !== suya)) : new Set([...a, suya])))}
              >
                <Flecha size={13} aria-hidden="true" />
                <Folder size={15} aria-hidden="true" />
                <code>{visible(nombre)}</code>
              </button>
              {abierta && <ul>{dibujar(hija, suya, nivel + 1)}</ul>}
            </li>
          );
        })}
        {rama.archivos.map((a) => archivo(a, a.slice(base.length), nivel))}
      </>
    );
  }

  if (abierto)
    return (
      <div className="cambios">
        <div className="cambios-cabecera">
          <Boton onClick={() => setAbierto(null)}>
            <ArrowLeft size={14} aria-hidden="true" /> {t.volver}
          </Boton>
          {boton}
        </div>
        <section className="cambios-archivo" aria-label={visible(abierto.ruta)}>
          <h3>{visible(abierto.ruta)}</h3>
          {error ? <p role="alert">{error}</p> : abierto.datos ? <Codigo detalle={abierto.datos} ajustar={ajustar} /> : <p>{t.leyendo}</p>}
        </section>
        <p>{t.soloLeer}</p>
      </div>
    );

  const palabra = busca.trim().toLowerCase();
  const halladas = palabra ? (rutas ?? []).filter((r) => r.toLowerCase().includes(palabra)) : null;
  return (
    <div className="cambios">
      <label className="buscar">
        <Search size={15} aria-hidden="true" />
        <input type="search" aria-label={t.buscar} placeholder={t.buscar} value={busca} onChange={(e) => setBusca(e.target.value)} />
      </label>
      {error && <p role="alert">{error}</p>}
      {!rutas && !error && <p>{t.leyendo}</p>}
      {rutas?.length === 0 && <p>{sinGit ? t.sinGit : t.vacia}</p>}
      <ul className="cambios-lista arbol" aria-label={t.titulo}>
        {halladas ? halladas.slice(0, A_LA_VISTA).map((r) => archivo(r, r, 0)) : dibujar(raiz, "", 0)}
      </ul>
      {halladas?.length === 0 && <p>{t.nada}</p>}
      {halladas && halladas.length > A_LA_VISTA && <p>{t.muchos(halladas.length)}</p>}
      <p>{t.soloLeer}</p>
    </div>
  );
}
