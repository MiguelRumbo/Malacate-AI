import "./Cuenta.css";

/** Líneas que entran y salen. */
export const Cuenta = ({ mas, menos }: { mas: number | null; menos: number | null }) => (
  <span className="cuenta">
    {!!mas && <span className="mas">+{mas}</span>}
    {!!menos && <span className="menos">−{menos}</span>}
  </span>
);
