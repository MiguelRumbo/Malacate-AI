import type { NivelDeTrabajo, Tarea } from "../../contratos";

/**
 * Lo que delata cada trabajo, de lo más claro a lo menos. Se busca sin acentos ni mayúsculas.
 * Solo sirve para proponer: la persona lo ve antes de abrir y lo cambia. Medido en docs/investigacion/2026-12-31-elegir-la-ia-sola.md.
 */
const SENALES: [Tarea, RegExp][] = [
  ["Pruebas", /\b(escrib\w*|agreg\w*|cre\w*|haz|hacer|anad\w*|sub\w*|falta\w*)\b.{0,20}\b(pruebas|tests?|cobertura|casos de prueba|una prueba)\b/],
  ["Documentar", /\b(readme|changelog|(un|el) manual|comentarios a|notas de la version|document(a|ar|es)|escrib\w+ (un documento|la documentacion)|guia (de|para))\b/],
  ["Revisar", /\b(code review|(busca|verifica|valida)\w* .{0,30}(cambios|implementacion|pr|diff)|revis\w+ (mi|el|los|la|este|estos|esta)? ?(codigo|cambios?|diff|commit|pr|pull request|rama|seguridad)|audit(a|ar|es|oria))\b/],
  ["Sencilla", /\b(ortografia|typo|traduc\w+|traduz\w+|cambi(a|ar) (el|la) (texto|puerto|titulo|nombre|numero|color)|quit(a|ar) (el|la|ese|esa) (console\S*|espacio|coma|linea))/],
  ["Depurar", /\b(corri[gj]\w+|correg\w+|arregl\w+|solucion\w+|bugs?|errores|error|crash\w*|panic|truena|se (cierra|traba|congela|cae|duplica\w*)|no (funciona|sirve|carga|abre|guarda|responde)|fall(a|as|an|o|ando)|dejo de)\b/],
  ["Diseno", /\b(redisen\w+|disen(o|a|ar|es) (visual|(la|el|las|los|un|una) (pantallas?|interfaz|logo|boton|menu|portada|icono))|maqueta|paleta|tipografia|se ve[an]? (feo|fea|mal|horrible)|mas (moderno|bonito|limpio)|landing|interfaz)\b/],
  ["Reorganizar", /\b(refactor\w*|reorganiz\w+|codigo (repetido|muerto|duplicado)|simplific\w+|renombr\w+)\b/],
  ["Planear", /\b(haz un plan|plane(a|ar|es)|plan para|roadmap|arquitectura|en etapas|antes de (escribir|programar))\b/],
  ["Terminal", /\b(haz (el )?(commit|merge|push)|une la rama|instal(a|ar) las (dependencias|librerias)|despleg\w+|despliega|levant(a|ar) (los|el) contenedor\w*|compil(a|ar)|corre las pruebas|publica la version)\b/],
  ["Investigar", /\b(investig\w+|compar(a|ar|es|alo|arlo)|analiz\w+|averigu\w+|como funciona|explic(a|ar|ame)|que (tan|opciones|diferencia|conviene)|es viable|alternativas)\b/],
  ["Implementar", /\b(agreg\w+|anad\w+|implement(a|ar|es)|integr(a|ar|es)|incorpor\w+|cre(a|ar|es|ame)|desarroll\w+|program(a|ar)|haz (que|una|un)|conect(a|ar)|permit(e|a|ir))\b/],
];

/** «Que avise si el pago falla» no es un error por arreglar. */
const plano = (texto: string) =>
  texto
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/\bsi\b.{0,25}\bfall\w*/g, "");

/** `null`: no está claro. Es mejor no decir nada que proponer mal. */
export function sugerirTarea(texto: string): Tarea | null {
  const dicho = plano(texto);
  return SENALES.find(([, senal]) => senal.test(dicho))?.[0] ?? null;
}

const GRANDE = /\b(todo el (proyecto|sistema|repo\w*|codigo)|toda la (app|aplicacion|base)|desde cero|arquitectura|migr(a|ar|acion)\w*|reescrib\w+)\b/;
const DELICADO =
  /\b(pagos?|cobr\w+|tarjetas?|dinero|factur\w+|contrasenas?|claves?|tokens?|login|inici\w* (de )?sesion|autentic\w+|permisos|seguridad|cifr\w+|datos personales|produccion|borr\w+ (la|los|las) (base|datos|tablas?)|migr(a|ar|acion)\w*)\b/;

/** Cuánto pide, si lo escrito lo delata. `null`: lo normal para ese tipo de trabajo. Igual que en el puntaje, el riesgo manda. */
export function sugerirNivel(texto: string): NivelDeTrabajo | null {
  const dicho = plano(texto);
  const [grande, delicado] = [GRANDE.test(dicho), DELICADO.test(dicho)];
  return grande && delicado ? "Critico" : grande || delicado ? "Alto" : null;
}
