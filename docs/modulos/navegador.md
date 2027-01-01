# Módulo `navegador`

- Estado: en curso (cortes 3D y 6A). Comprobado en Linux, con IAs simuladas
- Contrato: `crates/contratos/src/navegador.rs` · versión 0.5.0
- Código: `crates/modulos/navegador/` · ventana: `app/src-tauri/src/vista.rs` · pantalla: `app/src/modulos/navegador/`

## Propósito

Dos cosas aparte:

- **La vista previa,** de la persona: ver una página de este equipo, señalar algo y dejar una nota para el hilo.
- **La página de una IA:** el hilo abre, lee, pulsa y escribe en su propia ventana, y la persona puede tomar el control.

## Contrato

| Función | Qué hace |
|---|---|
| `servidores()` | De 14 puertos comunes, en cuáles contesta algo |
| `direccion(texto)` | Entiende «3000», «localhost:3000/pagar» o la dirección completa. `Afuera` si no es de este equipo |
| `guion(senalar)` | Lo que se ejecuta en la página para empezar o dejar de señalar |
| `pregunta()` | Lo que se ejecuta para saber qué se señaló. Se entrega una sola vez |
| `entender(contesta)` | Lee la respuesta con topes: 2,000 caracteres por campo y 200 en el nombre. Dice también dónde estaba en la ventana (`Recuadro`), para recortar su foto |

Para la IA de un hilo:

| Función | Qué hace |
|---|---|
| `empezar(hilo)` | Las herramientas que recibe en su turno: `navegador_abrir`, `_leer`, `_pulsar` y `_escribir` |
| `preparar(hilo, clave, datos)` | Mira la página y dice qué se haría: `Accion::Navegar`. Con eso decide `permisos` |
| `usar(…, permitida)` | Lo hace, si la página sigue diciendo lo mismo, y devuelve cómo quedó |
| `terminar(hilo)` | Acabó el turno: la ventana se queda y la IA ya no la toca |
| `foto(hilo)` | Lo que se ve en su página, en PNG, si está donde la IA puede estar y Malacate no escribió ahí una contraseña ([ADR 0063](../adr/0063-recorrido-de-los-cambios.md)) |
| `tomar(hilo, si)` · `de_ia(hilo)` · `cerrar(hilo)` | Lo que usa la pantalla |
| `con_banco(banco)` | De dónde salen las contraseñas. Si la persona ya creó su banco, se ofrece también `navegador_entrar`: `src/entrar.js` busca el formulario, y con lo que eligió la persona lo llena, lo envía y lo vacía ([ADR 0032](../adr/0032-banco-de-credenciales.md)) |
| `sitio(texto)` | Cómo se llama ese sitio, para guardar una contraseña |
| `deja_ir(hilo, direccion)` | Si esa ventana puede ir ahí. La llama la ventana en cada salto |

Una lectura trae hasta 20,000 letras y 400 elementos; tras cada paso, 5,000. `src/pagina.js` es lo que se ejecuta en la página.

El módulo no conoce la ventana. La abre y la cierra el puente, que usa estas funciones. `Vista` dice qué página está abierta, si se está señalando, qué se señaló y a dónde quiso irse.

La nota se guarda con `hilos::anotar` (`Sobre::Elemento`), así que sobrevive a recargar la página y a cerrar la app. «Pedirlo ahora» la manda sin pasar por la lista, y la página se recarga cuando la IA termina; se apaga ahí mismo.

En Linux la nota lleva también una foto de lo señalado, que la persona ve y puede quitar antes. La toma el puente (`vista_foto`) y la guarda `hilos` como cualquier imagen.

## Cómo apagarlo

En Ajustes, Herramientas, «Vista previa» y «Navegador para las IAs». Apagada la vista previa no sale en el hilo ni se busca ningún puerto. Apagado el navegador de las IAs, ninguna recibe las herramientas.

## Decisiones de diseño

En los ADR [0021](../adr/0021-vista-previa-en-ventana-aparte.md) y [0031](../adr/0031-una-ia-usa-el-navegador.md).

## Pendientes y riesgos

- Con «window.open» no se abre nada, y a la IA no se le dice.
- Un marco de otro sitio se anota como si la página quisiera irse.
- Fuera de este equipo, a una pregunta de la página («¿Seguro?») se contesta siempre que no.
- En Windows y macOS la nota va sin foto ([ADR 0021](../adr/0021-vista-previa-en-ventana-aparte.md)).
- Falta comprobar Windows y macOS, y que una IA real la use bien.
