# Prueba real en Windows con Banco Simulado

Primera prueba de la versión 0.1.0 instalada en Windows 11, con Claude y Codex de verdad. Claude manejó la ventana con ratón y teclado, como lo haría una persona.

**Encargo:** crear desde Malacate un banco de mentira y usar todo lo que se pueda de la app.

**Resultado:** el chat con Claude funciona y construyó el banco. Lo que depende de Git, la terminal y Codex no funciona en Windows.

**Permisos:** MiguelRumbo dejó que Claude los contestara por él. Uno se aceptó sin leer: apareció en el mismo lugar que el anterior (ver 7). Solo ejecutaba las pruebas y listaba archivos.

## Lo que no funciona o confunde

**Corregido el mismo día, en el código:** la 1, la 4 y, con ellas, la 10; después, la 23. Se vio [en la ventana](#segunda-prueba-con-la-versión-corregida). Falta publicar una versión nueva: la 0.1.0 instalada sigue igual. Lo demás está pendiente. «Causa» dice si se comprobó o se supone.

### Importante

| # | Qué pasa | Causa |
|---|---|---|
| 1 | **Git no funciona en ningún proyecto.** Detalles dice que la carpeta no es un repositorio, y sí lo es. Fallan también Cambios, Archivos, «Abrir hilo», los pipelines, «Seguir por otro camino» y Agenda | Comprobada: Malacate guarda la carpeta como `\\?\C:\…` ([carpetas.rs](../../crates/nucleo/src/carpetas.rs), línea 10) y Git no entiende esa forma en `--git-dir`. Con `C:\…` responde bien |
| 2 | **Codex no puede ejecutar nada.** Todo comando falla, y después de permitirlo falla otra vez. No pudo ni leer un archivo | Comprobada en parte: con el perfil de permisos de Malacate, Codex contesta «elevated Windows sandbox requires effective `:root` read access». Fuera de Malacate su encierro sí funciona. Al permitirlo da otro error, «setup refresh had errors», sin causa conocida |
| 3 | **La terminal no sirve.** Queda negra y no acepta teclas | Supuesta: la consola de Windows pregunta algo al abrir y la pantalla todavía no escucha ([Consola.tsx](../../app/src/modulos/terminal/Consola.tsx)) |
| 4 | **En Auto pide permiso para cada archivo del propio proyecto**, también para leerlo: «No se pudo comprobar qué archivos toca». Fueron 8 solo para crear el banco | La misma ruta de la 1: [rutas.rs](../../crates/modulos/permisos/src/rutas.rs) compara `C:\…` con `\\?\C:\…` |
| 5 | **El permiso de PowerShell no enseña el comando**, solo la palabra «PowerShell». Se decide a ciegas | Comprobada en el código: [claude.rs](../../crates/modulos/motores/src/adaptadores/claude.rs), línea 298, solo reconoce `Bash` |
| 6 | **Al reabrir la app, un chat en Plan vuelve a Auto**, y la IA elegida a «Que elija Malacate». No avisa | Comprobada en el código: la elección vive solo en memoria ([App.tsx](../../app/src/App.tsx), línea 111) |

### Media

| # | Qué pasa |
|---|---|
| 7 | Un permiso nuevo aparece justo donde estaba el anterior: con dos toques seguidos se acepta algo sin leerlo. Otras veces la lista se mueve y el toque se pierde |
| 8 | Al pedir permiso para escribir un archivo no se ve qué va a escribir: la flecha del detalle abre vacío |
| 9 | La ventana del navegador de la IA se abre encima y tapa el permiso que espera |
| 10 | Tres mensajes culpan al proyecto por la falla 1: «debe ser un repositorio de Git», «todavía no tiene nada guardado en Git» y «no pudo leer el repositorio» |
| 11 | Si Git no tiene nombre ni correo, Malacate no avisa. El guardado falla y la IA decide sola con qué autor firmar |
| 12 | «Buscar» no encuentra la página del proyecto si solo escucha en IPv6, lo habitual con Node y `localhost`. Escribiendo la dirección sí abre |
| 13 | «Ninguna otra tiene cuota ahora», aunque Codex tenía: solo estaba apagado en el proyecto. El selector de IA no dice que se enciende en Motores (era la 14 de [Trip-Rank](2026-12-24-prueba-real-con-trip-rank.md)) |
| 14 | «Actualizar», en Motores, no vio las IAs recién instaladas hasta reiniciar la app. Causa desconocida |
| 15 | Comandos que solo leen (`git log`, `ls`, `node --version`) piden permiso |

### Menor

| # | Qué pasa |
|---|---|
| 16 | Dice «cambió 1 archivo» cuando la escritura falló y no cambió ninguno |
| 17 | Detener un turno anota el permiso pendiente como «Venció sin respuesta» y enseña un error en inglés |
| 18 | En Ajustes, pulsar el proyecto que ya está elegido no hace nada; solo se sale con «Volver a la conversación» |
| 19 | Consultar una página de este equipo se avisa como «Se conecta a internet o a otro equipo» |
| 20 | Se ven nombres técnicos: `\\?\C:\…`, `mcp__malacate__navegador_pulsar`, `ToolSearch: select:…`, `<tool_use_error>` y «Default (recommended)» |
| 21 | Al desplazar la página, las pestañas del proyecto y de Equipo se van con ella |
| 22 | Cerrar la terminal dejó vivo un proceso de consola hasta cerrar la app |

### Encontrado en la segunda prueba

| # | Qué pasa | Estado |
|---|---|---|
| 23 | «Terminar y entregar» decía «No se pudo revisar su copia», y la copia estaba bien. Git anota `C:/…` y la pantalla la comparaba letra por letra con `C:\…` | Corregida en [git](../../crates/modulos/git/src/lib.rs), con su prueba |
| 24 | Al abrir un hilo dice por un momento «en la rama En ninguna rama», mientras carga | Pendiente, menor |
| 25 | Sin nombre ni correo en Git no se puede juntar. El aviso es claro, pero llega hasta el final y desde la app no se pueden poner (ver 11) | Pendiente, media |

## Segunda prueba, con la versión corregida

Compilada desde el código y con una copia de los datos. Encargo: el hilo «Saldo total», que suma el saldo de todas las cuentas.

- **Abrir hilo** creó su rama y su copia aparte, y avisó que no vería los 2 archivos sin guardar.
- **Auto** dejó pasar tres ediciones y las pruebas sin preguntar. Antes, el freno detuvo un comando que incluía borrar un archivo.
- **Trabajo** dibuja el hilo y dice qué le falta guardar.
- **Juntar y terminar** llevó 2 archivos a `main`. Los 2 que estaban sin guardar siguieron intactos.

### Si la app se cierra a media tarea

La ventana se cerró mientras el hilo esperaba un permiso. Al reabrir:

1. El hilo dice «Se detuvo: se cerró la app» y aparece en «Te necesita».
2. El comando que esperaba permiso no se ejecutó y ya no se puede aceptar.
3. Dentro explica «Este turno quedó interrumpido» y ofrece «Continuar» o «Seguir con Codex».
4. Al continuar, la IA revisó primero la copia, vio que no había quedado nada y terminó el encargo.

No se perdió ni se repitió nada. No se probó cerrarla mientras la IA escribía un archivo.

## Lo que sí funcionó en Windows

- Instalar, abrir y agregar la carpeta, con el diálogo en español.
- Un encargo completo con Claude: ocho archivos, sus pruebas y un commit.
- El navegador de la IA: creó cuentas, depositó, transfirió y recargó la página.
- Vista previa, «Señalar algo», mandar la nota al chat y recargar al terminar.
- Pasar de Claude a Codex y de regreso: Claude terminó lo pendiente sin que se le repitiera.
- «Te necesita», «No permitir», Detener y escribir a media tarea.
- Modo Plan: no creó el archivo que se le pidió.
- Memoria: la IA recibió la decisión guardada.
- Ver quién haría un trabajo en Reparto, Consumo, respaldo a mano, frenos, colores claros y ventana completa.
- Cerrar y reabrir: siguen la conversación, la memoria y las IAs encendidas.

## Cómo quedó el banco

En `Videos\Banco-Simulado`: el hilo «Saldo total» ya junto en `main` (`bd75a01`) y, sin guardar en Git, el botón «Retirar» en rojo. Sus 16 pruebas pasan. Sus commits llevan un autor ficticio, «Prueba Malacate»; los siguientes ya llevarán el de MiguelRumbo. La copia del hilo sigue en `Malacate\banco-simulado\saldo-total`. A mano, un depósito de 500.75 y un retiro de 100.25 dejan 400.50.

## Sin probar

- **Ya no lo bloquea la 1, falta probarlo:** comparar dos IAs, pasos de un pipeline, ayudantes y trabajos programados.
- **Falta algo:** Antigravity (sin instalar) y GitHub (sin `gh` ni repositorio en internet).
- **No se llegó:** pedir algo a un agente, modo Preguntar, pegar imágenes, agregar archivos en Contexto, volver a un respaldo, contraseñas, conectores en uso, nube y relevo por falta de cuota.

## Por dónde empezar

La 1 y la 4 salían de la misma ruta y ya están ([L-0020](../LECCIONES.md)). Sigue la 2. Las [pruebas de cada pull request](../../.github/workflows/checks.yml) corren solo en Linux: con Windows incluido, la 1 se habría visto antes.

## Cómo repetirla

Con la app instalada, agregar una carpeta que tenga `.git` y al menos un commit. La 1 se ve en Detalles sin gastar cuota. Para la ruta:

```powershell
git --git-dir=\\?\C:\ruta\al\proyecto\.git status
```
