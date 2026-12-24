/** Lo que corrió una acción, si fue un comando. Cada CLI lo anuncia a su modo. */
export function comandoDe(que: string): string | null {
  return /^(?:Bash|PowerShell|comando|run_command|Run command):\s*(.+)$/is.exec(que)?.[1] ?? null;
}

/** Los archivos que cambió una acción. */
export function archivosDe(que: string): string[] {
  const uno = /^(?:Edit|Write|MultiEdit|NotebookEdit):\s*(.+)$/s.exec(que)?.[1];
  if (uno) return [uno];
  // Codex: «archivos: update a.ts, add b.ts».
  const varios = /^archivos:\s*(.+)$/s.exec(que)?.[1];
  return varios ? varios.split(", ").map((v) => v.replace(/^\S+ /, "")) : [];
}
