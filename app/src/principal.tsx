import { createRoot } from "react-dom/client";
import { App, VISTAS } from "./App";
import { puenteDelEntorno } from "./puente";
import "./ui/tokens.css";

// `?escena=vacio|permiso|ventana|agregar|relevo|espera|motores|contexto|trabajo|reparto|agentes|aprendizaje|nuevo|necesita|ajustes|consumo|consumo-sin-datos` elige qué enseña el navegador; dentro de la ventana no hace nada.
const escena = new URLSearchParams(location.search).get("escena");
const puente = puenteDelEntorno(escena);

createRoot(document.getElementById("raiz")!).render(<App puente={puente} agregando={escena === "agregar"} vista={escena === "consumo-sin-datos" ? "consumo" : (VISTAS.find((v) => v === escena) ?? "hilo")} />);
