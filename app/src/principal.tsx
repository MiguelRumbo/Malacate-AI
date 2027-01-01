import { createRoot } from "react-dom/client";
import { App, VISTAS } from "./App";
import { puenteDelEntorno } from "./puente";
import "./ui/tokens.css";

// `&hilos` lo enseña con trabajo a medias.
// `?escena=…` elige qué enseña el navegador: una de `VISTAS` o una de las de `puenteDelEntorno`. Dentro de la ventana no hace nada.
const pedido = new URLSearchParams(location.search);
const escena = pedido.get("escena");
const puente = puenteDelEntorno(escena, pedido.has("hilos"));

createRoot(document.getElementById("raiz")!).render(<App puente={puente} agregando={escena === "agregar"} vista={escena === "consumo-sin-datos" ? "consumo" : (VISTAS.find((v) => v === escena) ?? (escena ? "hilo" : "inicio"))} />);
