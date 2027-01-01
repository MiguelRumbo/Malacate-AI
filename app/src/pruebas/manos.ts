import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { textos } from "../textos/es";

/** Abre un menú y elige algo de él. Sin nombre, el de tres puntos: en un hilo es la pestaña de la derecha, que se queda abierta. */
export async function delMenu(opcion: string | RegExp, menu: string | RegExp = textos.menus.mas, donde: Pick<typeof screen, "findByRole" | "getByRole"> = screen) {
  const boton = await donde.findByRole("button", { name: menu });
  const enPestana = boton.hasAttribute("aria-controls");
  if (!enPestana || boton.getAttribute("aria-expanded") !== "true") await userEvent.click(boton);
  const lista = within(await donde.findByRole(enPestana ? "complementary" : "menu", enPestana ? { name: menu } : undefined));
  const todas = [...lista.queryAllByRole("menuitem"), ...lista.queryAllByRole("menuitemradio"), ...(enPestana ? lista.getAllByRole("button") : [])];
  const suya = todas.find((b) => {
    const nombre = (b.querySelector(".menu-texto")?.firstChild?.textContent ?? b.textContent ?? "").trim();
    return typeof opcion === "string" ? nombre === opcion : opcion.test(nombre);
  });
  if (!suya) throw new Error(`No está «${opcion}» en el menú: ${todas.map((b) => b.textContent).join(" | ")}`);
  await userEvent.click(suya);
}

/** Llena el formulario de un hilo nuevo; el nombre está en «Más opciones». */
export async function llenarHilo(objetivo: string, titulo?: string) {
  const t = textos.abrirHilo;
  await userEvent.type(await screen.findByRole("textbox", { name: t.objetivo }), objetivo);
  if (!titulo) return;
  await masOpciones();
  const campo = screen.getByRole("textbox", { name: t.titulo });
  await userEvent.clear(campo);
  await userEvent.type(campo, titulo);
}

export async function masOpciones() {
  const boton = await screen.findByRole("button", { name: textos.abrirHilo.mas });
  if (boton.getAttribute("aria-expanded") !== "true") await userEvent.click(boton);
}

/** Enseña con qué agente, IA y modo se abre. */
export const cambiarQuien = async () => userEvent.click(await screen.findByRole("button", { name: textos.abrirHilo.cambiar }));

/** Pasa a una parte del hilo. En el chat del proyecto están en «Más»; en un hilo, arriba. */
export async function irA(parte: "conversacion" | "cambios" | "vista" | "terminal" | "detalles") {
  const t = textos.vistaHilo;
  await screen.findByRole("button", { name: textos.menus.mas });
  const nav = screen.queryByRole("navigation", { name: t.partes });
  if (!nav || parte === "detalles") return delMenu(t.ver[parte]);
  const nombre = parte === "conversacion" ? textos.pestanas.hilo : t.ver[parte];
  await userEvent.click(within(nav).getByRole("button", { name: new RegExp(`^${nombre}`) }));
}
