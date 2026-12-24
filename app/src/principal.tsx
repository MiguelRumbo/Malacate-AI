import { createRoot } from "react-dom/client";
import { App, VISTAS } from "./App";
import { puenteDelEntorno } from "./puente";
import "./ui/tokens.css";

// `?escena=vacio|permiso|agregar|relevo|espera|motores|contexto|trabajo|reparto|agentes|nuevo|necesita|ajustes` elige qué enseña el navegador; dentro de la ventana no hace nada.
const escena = new URLSearchParams(location.search).get("escena");
const puente = puenteDelEntorno(escena);

createRoot(document.getElementById("raiz")!).render(<App puente={puente} agregando={escena === "agregar"} vista={VISTAS.find((v) => v === escena) ?? "hilo"} />);
