/** El malacate: un huso con el hilo de las tres IAs enrollado. */
export function Simbolo() {
  return (
    <svg width="18" height="26" viewBox="0 0 18 26" aria-hidden="true">
      <rect x="8" width="2" height="26" rx="1" fill="var(--tinta)" />
      <ellipse cx="9" cy="12.5" rx="9" ry="6.5" fill="var(--codex)" />
      <rect x="1" y="9.5" width="16" height="2" rx="1" fill="var(--claude)" />
      <rect x="1" y="13.5" width="16" height="2" rx="1" fill="var(--antigravity)" />
    </svg>
  );
}
