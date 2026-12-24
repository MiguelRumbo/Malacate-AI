import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { textos } from "../textos/es";
import { AccionLinea } from "../ui/AccionLinea";
import { BloqueGrana } from "../ui/BloqueGrana";
import { CajaEscribir } from "../ui/CajaEscribir";
import { MensajePersona } from "../ui/MensajePersona";
import { Menu } from "../ui/Menu";
import { Respuesta } from "../ui/Respuesta";

test("respuesta_sin_html: el HTML se ve como texto", () => {
  const { container } = render(<Respuesta texto={'<img src=x onerror="alert(1)">\n\n<script>alert(2)</script>\n\nhola <b>tú</b>'} />);
  expect(container.querySelector("img, script, b")).toBeNull();
  expect(container.textContent).toContain('<img src=x onerror="alert(1)">');
  expect(container.textContent).toContain("<script>alert(2)</script>");
  expect(container.textContent).toContain("<b>tú</b>");
});

test("respuesta_sin_html: un enlace no navega y muestra su dirección", () => {
  const { container } = render(<Respuesta texto={"[entra aquí](https://ejemplo.test/a) y https://otro.test/b\n\n[^1] nota\n\n[^1]: pie"} />);
  expect(container.querySelector("a, [href]")).toBeNull();
  expect(container.textContent).toContain("entra aquí (https://ejemplo.test/a)");
  expect(container.textContent?.match(/otro\.test/g)).toHaveLength(1);
});

test("respuesta_sin_html: javascript: no se conserva", () => {
  const { container } = render(<Respuesta texto={"[pulsa](javascript:alert(1)) ![x](javascript:alert(2))"} />);
  expect(container.innerHTML).not.toContain("javascript:");
  expect(container.textContent).toContain("pulsa");
});

test("respuesta_sin_html: las imágenes de markdown no se cargan", () => {
  const { container } = render(<Respuesta texto={"![gato](https://ejemplo.test/gato.png)"} />);
  expect(container.querySelector("img")).toBeNull();
  expect(container.textContent).toContain("gato");
  expect(container.textContent).toContain("https://ejemplo.test/gato.png");
});

const opciones = [
  { id: "bajo", nombre: "Bajo" },
  { id: "medio", nombre: "Medio" },
  { id: "alto", nombre: "Alto" },
];

test("el Menu se usa con flechas, Enter y Escape, y el foco vuelve a su botón", async () => {
  const usuario = userEvent.setup();
  const alElegir = vi.fn();
  render(<Menu etiqueta="Esfuerzo" valor="medio" opciones={opciones} alElegir={alElegir} />);
  const boton = screen.getByRole("button", { name: "Esfuerzo: Medio" });
  boton.focus();

  await usuario.keyboard("{Enter}");
  const enfocada = () => document.activeElement?.textContent;
  expect(enfocada()).toBe("Medio");
  await usuario.keyboard("{ArrowDown}{ArrowDown}");
  expect(enfocada()).toBe("Bajo");
  await usuario.keyboard("{ArrowUp}");
  expect(enfocada()).toBe("Alto");
  await usuario.keyboard("{Enter}");
  expect(alElegir).toHaveBeenCalledWith("alto");
  expect(screen.queryByRole("menu")).toBeNull();
  expect(document.activeElement).toBe(boton);

  await usuario.keyboard("{ArrowDown}");
  expect(screen.queryByRole("menu")).not.toBeNull();
  await usuario.keyboard("{Escape}");
  expect(screen.queryByRole("menu")).toBeNull();
  expect(document.activeElement).toBe(boton);
});

function caja(alEnviar = vi.fn(), extra: { trabajando?: boolean; alDetener?: () => void } = {}) {
  render(<CajaEscribir alEnviar={alEnviar} trabajando={false} alDetener={() => {}} {...extra} />);
  return { alEnviar, campo: screen.getByRole<HTMLTextAreaElement>("textbox") };
}

test("Enter envía y Shift+Enter hace salto de línea", async () => {
  const usuario = userEvent.setup();
  const { alEnviar, campo } = caja();
  await usuario.type(campo, "uno{Shift>}{Enter}{/Shift}dos");
  expect(campo.value).toBe("uno\ndos");
  expect(alEnviar).not.toHaveBeenCalled();
  await usuario.keyboard("{Enter}");
  expect(alEnviar).toHaveBeenCalledExactlyOnceWith("uno\ndos");
  expect(campo.value).toBe("");
});

test("con composición de teclado, Enter no envía", () => {
  const { alEnviar, campo } = caja();
  fireEvent.change(campo, { target: { value: "にほん" } });
  fireEvent.keyDown(campo, { key: "Enter", isComposing: true });
  fireEvent.keyDown(campo, { key: "Enter", keyCode: 229 });
  expect(alEnviar).not.toHaveBeenCalled();
});

test("si el envío falla, el texto no se pierde", async () => {
  const usuario = userEvent.setup();
  const { campo } = caja(vi.fn(() => Promise.reject(new Error("sin base"))));
  await usuario.type(campo, "no me borres{Enter}");
  expect(campo.value).toBe("no me borres");
  expect(screen.getByRole("alert").textContent).toBe(textos.caja.noSeEnvio);
});

test("mientras trabaja, el botón es Detener", async () => {
  const usuario = userEvent.setup();
  const alDetener = vi.fn();
  caja(vi.fn(), { trabajando: true, alDetener });
  expect(screen.queryByRole("button", { name: textos.caja.enviar })).toBeNull();
  await usuario.click(screen.getByRole("button", { name: textos.caja.detener }));
  expect(alDetener).toHaveBeenCalledOnce();
});

test("una salida larga se corta hasta pedir «Ver todo»", async () => {
  const usuario = userEvent.setup();
  const salida = Array.from({ length: 500 }, (_, i) => `línea ${i}`).join("\n");
  const { container } = render(<AccionLinea que="Probó" bien salida={salida} />);
  expect(container.querySelector("pre")?.textContent).not.toContain("línea 499");
  await usuario.click(screen.getByText(textos.accion.verTodo));
  expect(container.querySelector("pre")?.textContent).toContain("línea 499");
});

test("el comando enseña los caracteres que lo disfrazarían", () => {
  const { container } = render(<BloqueGrana titulo="t" comando={"echo \u202Eoculto\u0007"} acciones={null} />);
  expect(container.querySelector("pre")?.textContent).toBe("echo \\u{202E}oculto\\u{7}");
});

test("pulsar con el ratón en el menú no le quita el foco (WebKit lo cerraría antes del clic)", async () => {
  const usuario = userEvent.setup();
  render(<Menu etiqueta="Esfuerzo" valor="medio" opciones={opciones} alElegir={() => {}} />);
  const boton = screen.getByRole("button", { name: "Esfuerzo: Medio" });
  await usuario.click(boton);
  expect(fireEvent.mouseDown(screen.getByRole("menuitemradio", { name: "Alto" }))).toBe(false);
  expect(fireEvent.mouseDown(boton)).toBe(false);
});

test("Enviar sigue en tinta con la caja vacía, y no envía nada", async () => {
  const usuario = userEvent.setup();
  const { alEnviar, campo } = caja();
  const boton = screen.getByRole<HTMLButtonElement>("button", { name: textos.caja.enviar });
  expect(boton.disabled).toBe(false);
  await usuario.type(campo, "   {Enter}");
  await usuario.click(boton);
  expect(alEnviar).not.toHaveBeenCalled();
});

test("un_mensaje_muy_largo_se_recorta_y_se_puede_ver_completo", async () => {
  const largo = "línea\n".repeat(200);
  const { container } = render(<MensajePersona texto={largo} />);
  expect(container.querySelector("p")!.textContent!.split("\n").length).toBeLessThan(25);
  await userEvent.click(screen.getByRole("button", { name: textos.mensaje.completo }));
  expect(container.querySelector("p")!.textContent).toBe(largo);
});
