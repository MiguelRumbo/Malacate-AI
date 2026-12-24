# Módulo `navegador`

- Estado: en curso (corte 3D). Comprobado en Linux
- Contrato: `crates/contratos/src/navegador.rs` · versión 0.1.0
- Código: `crates/modulos/navegador/` · ventana: `app/src-tauri/src/vista.rs` · pantalla: `app/src/modulos/navegador/`

## Propósito

Ver una página que corre en este equipo, señalar algo y dejar una nota para el hilo.

## Contrato

| Función | Qué hace |
|---|---|
| `servidores()` | De 14 puertos comunes, en cuáles contesta algo |
| `direccion(texto)` | Entiende «3000», «localhost:3000/pagar» o la dirección completa. `Afuera` si no es de este equipo |
| `guion(senalar)` | Lo que se ejecuta en la página para empezar o dejar de señalar |
| `pregunta()` | Lo que se ejecuta para saber qué se señaló. Se entrega una sola vez |
| `entender(contesta)` | Lee la respuesta con topes: 2,000 caracteres por campo y 200 en el nombre |

El módulo no conoce la ventana. La abre y la cierra el puente, que usa estas funciones. `Vista` dice qué página está abierta, si se está señalando, qué se señaló y a dónde quiso irse.

La nota se guarda con `hilos::anotar` (`Sobre::Elemento`), así que sobrevive a recargar la página y a cerrar la app.

## Cómo apagarlo

En Ajustes, «GitHub y vista previa». Apagado no hay pestaña ni se busca ningún puerto.

## Decisiones de diseño

En el [ADR 0021](../adr/0021-vista-previa-en-ventana-aparte.md).
