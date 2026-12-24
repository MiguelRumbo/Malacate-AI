import { createRoot } from "react-dom/client";
import { App } from "./App";
import { puenteDelEntorno } from "./puente";
import "./ui/tokens.css";

// `?escena=vacio|permiso|agregar|relevo|espera|motores|memoria` elige qué enseña el navegador; dentro de la ventana no hace nada.
const escena = new URLSearchParams(location.search).get("escena");
const puente = puenteDelEntorno(escena);

createRoot(document.getElementById("raiz")!).render(<App puente={puente} agregando={escena === "agregar"} vista={escena === "motores" || escena === "memoria" ? escena : "hilo"} />);
