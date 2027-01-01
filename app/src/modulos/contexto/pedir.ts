import { useCallback, useState } from "react";

/** Una cosa a la vez, con su error a la vista. `explicar` lo pone en palabras. */
export function usePedir(explicar: (error: unknown) => string) {
  const [ocupado, setOcupado] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const decir = useCallback((e: unknown) => setError(explicar(e)), [explicar]);
  /** `true` si salió bien. */
  async function pedir(accion: () => Promise<void>, alFallar?: (e: unknown) => void) {
    if (ocupado) return false;
    setOcupado(true);
    setError(null);
    let bien = true;
    try {
      await accion();
    } catch (e) {
      bien = false;
      decir(e);
      alFallar?.(e);
    }
    setOcupado(false);
    return bien;
  }
  return { ocupado, error, decir, pedir, callar: () => setError(null) };
}
