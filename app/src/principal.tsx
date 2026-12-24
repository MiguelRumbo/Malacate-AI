import { createRoot } from "react-dom/client";
import { textos } from "./textos/es";
import "./ui/tokens.css";

createRoot(document.getElementById("raiz")!).render(<h1>{textos.app}</h1>);
