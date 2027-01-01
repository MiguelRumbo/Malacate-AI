import { cleanup } from "@testing-library/react";
import { afterEach, beforeEach } from "vitest";

// La ventana de siempre: con menos, la barra se queda en íconos. jsdom no mide las consultas con `innerWidth`.
beforeEach(() => {
  if (typeof window === "undefined") return;
  window.innerWidth = 1440;
  localStorage.clear();
  window.matchMedia = (media) => {
    const tope = /max-width: (\d+)px/.exec(media)?.[1];
    return { media, matches: tope !== undefined && window.innerWidth <= Number(tope), addEventListener() {}, removeEventListener() {} } as unknown as MediaQueryList;
  };
});
afterEach(cleanup);
