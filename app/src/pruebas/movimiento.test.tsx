import { act, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { Cifras } from "../ui/Cifras";
import { enOtroLugar } from "../ui/levantar";
import { barrer } from "../ui/movimiento";
import { Pliega } from "../ui/Pliega";

/** jsdom no anima: cada animación espera a que la prueba la acabe. */
let acabar: (() => void)[] = [];
const acabarTodas = () => act(async () => acabar.splice(0).forEach((f) => f()));

beforeEach(() => {
  acabar = [];
  Element.prototype.animate = vi.fn(() => ({ finished: new Promise<void>((r) => acabar.push(r)) }) as unknown as Animation);
});
afterEach(() => void delete (Element.prototype as Partial<Element>).animate);

const lista = (quienes: string[]) => (
  <ul>
    <Pliega>
      {quienes.map((q) => (
        <li key={q}>{q}</li>
      ))}
    </Pliega>
  </ul>
);
const vistos = () => [...document.querySelectorAll("li")].map((l) => l.textContent);

test("lo que se quita se pliega en su lugar, ya no se puede usar y después se va", async () => {
  const { rerender } = render(lista(["a", "b", "c"]));
  rerender(lista(["a", "c"]));
  expect(vistos()).toEqual(["a", "b", "c"]);
  expect(screen.getByText("b").getAttribute("aria-hidden")).toBe("true");
  expect(screen.getByText("b").hasAttribute("inert")).toBe(true);
  await acabarTodas();
  expect(vistos()).toEqual(["a", "c"]);
});

test("si vuelve antes de irse, se queda", async () => {
  const { rerender } = render(lista(["a", "b"]));
  rerender(lista(["a"]));
  rerender(lista(["a", "b"]));
  await acabarTodas();
  expect(vistos()).toEqual(["a", "b"]);
  expect(screen.getByText("b").hasAttribute("aria-hidden")).toBe(false);
});

test("una cifra rueda y el lector de pantalla solo oye la nueva", () => {
  vi.useFakeTimers();
  try {
    const { container, rerender } = render(<Cifras texto="1 cosa te espera" />);
    expect(container.innerHTML).toBe("1 cosa te espera");
    rerender(<Cifras texto="3 cosas te esperan" />);
    expect(container.querySelector(".solo-lectores")?.textContent).toBe("3 cosas te esperan");
    expect(container.querySelector(".rueda")?.textContent).toBe("123");
    act(() => vi.advanceTimersByTime(400));
    expect(container.innerHTML).toBe("3 cosas te esperan");
  } finally {
    vi.useRealTimers();
  }
});

test("un texto sin cifras solo se descifra donde se pide", () => {
  const { container, rerender } = render(<Cifras texto="Claude trabaja" />);
  rerender(<Cifras texto="Listo" />);
  expect(container.innerHTML).toBe("Listo");
  rerender(<Cifras texto="Codex trabaja" descifra />);
  expect(container.querySelector(".solo-lectores")?.textContent).toBe("Codex trabaja");
});

test("mover uno recorre a los demás", () => {
  expect(enOtroLugar(["a", "b", "c", "d"], 0, 2)).toEqual(["b", "c", "a", "d"]);
  expect(enOtroLugar(["a", "b", "c", "d"], 3, 0)).toEqual(["d", "a", "b", "c"]);
});

describe("con menos movimiento", () => {
  beforeEach(() => void (window.matchMedia = (media) => ({ media, matches: media.includes("reduced-motion: reduce") }) as MediaQueryList));

  test("todo cambia de golpe y nada se pierde", async () => {
    const { rerender, container } = render(lista(["a", "b"]));
    rerender(lista(["a"]));
    expect(vistos()).toEqual(["a"]);
    rerender(<Cifras texto="1" />);
    rerender(<Cifras texto="2" />);
    expect(container.innerHTML).toBe("2");
    const cambiar = vi.fn(async () => {});
    await barrer("Oscura", cambiar);
    expect(cambiar).toHaveBeenCalledOnce();
    expect(Element.prototype.animate).not.toHaveBeenCalled();
  });
});

test("el telón sale aunque el cambio falle", async () => {
  const va = barrer("Oscura", () => Promise.reject(new Error("no se pudo")));
  const fallo = expect(va).rejects.toThrow("no se pudo");
  expect(document.querySelector(".telon")).toBeTruthy();
  await acabarTodas();
  await fallo;
  expect(document.querySelector(".telon")).toBeNull();
});

