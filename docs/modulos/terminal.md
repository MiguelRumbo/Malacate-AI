# Módulo `terminal`

- Estado: listo. Comprobado en Linux
- Contrato: `crates/contratos/src/terminal.rs` · versión 0.2.0
- Código: `crates/modulos/terminal/` · pantalla: `app/src/modulos/terminal/`

## Propósito

Dar a la persona una terminal en la carpeta de cada hilo, sin salir de Malacate.

## Contrato

| Función | Qué hace |
|---|---|
| `abrir(hilo, tamano)` | La abre en la carpeta del hilo. Si ya hay una, la conserva |
| `correr(hilo, tamano, orden)` | Abre un programa a la vista en lugar de la consola, con sus argumentos tal cual. Lo usa `nube`. No reemplaza a nada que siga corriendo |
| `ocupada(hilo)` | Si hay algo corriendo |
| `leer(hilo, desde)` | Lo que siguió a `desde`. Sin nada nuevo, espera hasta 10 segundos. `fin` dice que el programa terminó |
| `escribir(hilo, texto)` | Lo que se tecleó o pegó, hasta 64 KB |
| `ajustar(hilo, tamano)` | Cambia filas y columnas |
| `cerrar(hilo)`, `cerrar_todas()` | La termina con todo lo que abrió |

Errores: `Apagada`, `NoAbrio(por qué)`, `NoExiste`, `MuyLargo` y `Ocupada`.

El módulo no sabe qué carpeta es de cada hilo: el puente se la da al armarlo. Se cierra sola cuando el hilo va a la papelera.

## Qué no hace

- No guarda nada. Al cerrar la app, lo que salió se pierde.
- Las IAs no la ven, no escriben en ella y no pueden abrirla.
- No pasa por el freno: es la persona, con sus permisos.

## Cómo apagarlo

En Ajustes, «Poder abrir una terminal en un hilo». Apagado no se abren nuevas, tampoco si la pantalla lo pidiera; una abierta sigue hasta cerrarla.

## Decisiones de diseño

En el [ADR 0029](../adr/0029-terminal-propia-y-medidores.md).
