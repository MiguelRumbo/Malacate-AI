# Plan: hablas en el chat principal y él reparte

**Estado:** aprobado por MiguelRumbo el 2026-12-29, con las dos recomendaciones, las instalaciones y hasta 13 mensajes de prueba. Construida la parte B con IAs simuladas ([ADR 0049](../adr/0049-el-chat-principal-abre-y-dirige-hilos.md)); la C se probó el mismo día con Claude, Codex y OpenCode, y dejó una falla, ya resuelta con `ver_cambios` ([bitácora](../BITACORA.md)).

**Lo pidió MiguelRumbo:** que los hilos no se inicien a mano; que cada IA sepa qué puede hacer con Malacate y tenga herramientas para hacerlo; que primero planee y luego decida cuántos hilos abrir, cada uno en su copia; y poder entrar a cada hilo a revisar y comentar. También probar Copilot, OpenCode y Antigravity, y todas juntas.

## Qué verá la persona

1. Escribe en el chat principal lo que quiere.
2. La IA lee el proyecto y muestra un plan corto: las partes, qué toca cada una y quién la hará.
3. Malacate abre un hilo por parte, cada uno en su copia. Un cambio chico no abre ninguno.
4. A la derecha, el panel **Hilos** los agrupa: Te esperan, Trabajando, Terminados.
5. Cuando terminan, el chat principal retoma solo, revisa lo entregado, manda correcciones al hilo que toque o abre la parte siguiente.
6. Se puede entrar a cualquier hilo y escribirle. El chat principal se entera en su siguiente mensaje.

## Qué hay hoy

| Pieza | Hoy | Falta |
|---|---|---|
| Abrir hilos | La IA propone (`proponer_hilos`) y la persona los abre | Que se abran solos |
| Copia por hilo | Ya: cada hilo tiene carpeta y rama | — |
| Elegir IA | Ya: `reparto` decide por tipo de tarea | — |
| Hablarle a un hilo abierto | Solo la persona | Que también pueda el chat principal |
| Al terminar un hilo | La persona lo termina y su resumen espera al siguiente mensaje | Que entregue solo y el principal retome |
| Lo que sabe la IA de Malacate | Una guía dentro de las herramientas. No está comprobado que las cinco IAs se la muestren al modelo | Un manual en el primer mensaje, igual para todas |

`delegar` se queda: son ayudantes cortos, hasta tres a la vez. Los hilos son trabajos completos, que la persona ve y comenta.

## Cómo

**El manual.** Un texto corto que `hilos` pone al empezar cada conversación, donde ya van los archivos de IA del proyecto. No usa el «system prompt» de cada programa: cada uno lo recibe distinto, y así vale también tras un relevo. Al chat principal le explica cómo planear y repartir; a un hilo, cuál es su parte, que guarde su trabajo y que no publique. La persona lo puede leer, y agregar lo suyo por proyecto.

**Las herramientas del chat principal.** Ningún hilo ni ayudante las recibe.

| Herramienta | Qué hace |
|---|---|
| `abrir_hilos` | Recibe el plan y sus partes. Abre los hilos, o lo deja en propuesta, según el ajuste |
| `ver_hilos` | Los del proyecto: en qué van, con qué IA, su rama y su último resumen |
| `ver_cambios` | Lo que cambió un hilo, sin enseñar archivos con claves. Se agregó tras la parte C ([ADR 0051](../adr/0051-el-chat-principal-lee-los-cambios-de-un-hilo.md)) |
| `escribir_a_hilo` | Le manda un mensaje. Se ve en la conversación que lo mandó el chat principal |
| `detener_hilo` | Detiene uno que abrió el chat principal |

**El ajuste, por proyecto: «Abrir hilos».**

- **Solo:** muestra el plan y los abre.
- **Con tu visto bueno:** muestra el plan y espera un clic. Es lo de hoy.

**Lo que no cambia aunque sea solo**

- Publicar, borrar, contraseñas y los demás frenos siguen preguntando. Un hilo nunca tiene más libertad que el chat principal ni que el proyecto.
- Si el chat principal está en Plan, no abre hilos: propone.
- Lo que un hilo entrega llega al principal como dato, no como instrucciones.

**Topes, para no gastar sin control.** Hasta 5 hilos por plan. Trabajan a la vez los que digan los Ajustes, hoy 3. El principal retoma solo hasta 5 veces por cada mensaje de la persona; después se detiene y avisa. Retoma una vez cuando acaban todos los de una tanda, no una por hilo. Detener el chat principal detiene también lo que abrió.

**Que no se pisen.** Cada parte dice qué archivos toca. Si dos coinciden, `abrir_hilos` lo rechaza y pide juntarlas o hacerlas en orden. Es una ayuda, no una garantía: al juntar, Malacate revisa los choques como hoy.

**Lo que no está en Git no viaja.** Si hay cambios sin guardar, el plan lo dice antes de abrir.

## Parte A: probar las IAs que faltan

Va primero: si una falla, se arregla antes de construir encima. En un proyecto de prueba, desde la ventana de Malacate, en Windows.

| # | Qué | Necesita | Gasta |
|---|---|---|---|
| A1 | OpenCode con un modelo de esta PC: crear, publicar detenido, clave detenida, retomar | Instalar OpenCode 1.19.6, Ollama 0.40.26 y `gpt-oss:20b` (unos 14 GB). La tarjeta tiene 16 GB y hay 155 GB libres | Nada |
| A2 | Copilot: lo mismo | Instalar Copilot 1.0.129; MiguelRumbo inicia sesión | Hasta 4 mensajes |
| A3 | Antigravity: Plan, Preguntar y Acceso completo, con los arreglos de hoy | Nada | Hasta 4 mensajes |
| A4 | Relevo entre las cinco, en un mismo hilo | A1 a A3 | Hasta 5 mensajes, uno por IA |
| A5 | Ver si cada una muestra al modelo la guía de las herramientas y sabe usar `proponer_hilos` | Va dentro de A1 a A4 | Nada aparte |

**Aviso sobre Copilot:** el 2026-12-29 GitHub contestó que la cuenta no tiene cuota para sus revisiones. Puede que tampoco responda aquí. Si pasa, se comprueba que Malacate lo diga bien y siga con otra, y el resto queda pendiente.

## Parte B: construirlo

| # | Tarea | Módulos | Cómo se comprueba |
|---|---|---|---|
| B1 | ADR que cambia el punto 7 del 0016, requisitos nuevos, contratos y migración | contratos, docs | Tipos al día; abre una base anterior |
| B2 | El manual, igual para las cinco | hilos, contexto | Lo recibe la primera y la que releva; una vez por conversación |
| B3 | `abrir_hilos` con sus topes y el ajuste | delegacion, hilos, proyectos | Solo abre; con visto bueno espera; no pasa del tope ni abre dos veces |
| B4 | `ver_hilos`, `escribir_a_hilo`, `detener_hilo` | delegacion, hilos | Un hilo no puede usarlas ni tocar otro proyecto |
| B5 | Entregar solo y retomar una vez por tanda | hilos | Cerrar la app a la mitad no repite nada; se detiene al llegar al tope; no retoma si la persona lo detuvo |
| B6 | El plan en la conversación, el panel Hilos y el ajuste | app | Pruebas de pantalla, con teclado |
| B7 | Revisión de seguridad: un archivo o un hilo que intenta abrir más hilos o darse permisos | todos | Pruebas de ataque |

Orden: B1; luego B2 y B3; B4 y B5; B6; B7. Todo con IAs simuladas, sin gastar.

## Parte C: todas juntas

Un proyecto de prueba, un solo mensaje en el chat principal y tres hilos con IAs distintas. Se comprueba que planea, abre, nadie se pisa, un hilo recibe una corrección, el principal retoma y todo se junta. Después se repite con otra IA en el chat principal. **Gasta unos 20 mensajes** entre todas; se pide permiso en ese momento, con la cuenta exacta.

## Decisiones de MiguelRumbo

1. **¿Se abren solos o con visto bueno?** Recomendación: **solos**, con el plan a la vista y los topes de arriba. Los proyectos que ya existen quedan como hoy hasta que él lo cambie.
2. **¿Quién junta el trabajo de los hilos con el proyecto?** Recomendación: **la persona, con el botón Juntar**. El chat principal dice qué está listo y en qué orden. Es el único paso que cambia la carpeta del proyecto.

## Riesgos

- **Gasta más cuota:** cada hilo es otra IA trabajando, y el principal gasta al revisar. Por eso los topes y no abrir hilos para cambios chicos.
- **Un modelo chico reparte mal.** Si el chat principal queda en un modelo de esta PC tras un relevo, propone en vez de abrir solo.
- **La IA puede no seguir el manual.** Los topes y los permisos los aplica la app, no el texto.
