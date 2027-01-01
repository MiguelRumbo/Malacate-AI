# Módulo `pipelines`

- Estado: construido con IAs simuladas (corte 5A)
- Contrato: `crates/contratos/src/pipelines.rs` · versión 0.2.0
- Código: `crates/modulos/pipelines/` · pantalla: `app/src/modulos/pipelines/`

## Propósito

Guardar una forma de trabajar por pasos y repetirla, con paradas para la persona.

## Contrato

| Método | Qué hace | Errores propios |
|---|---|---|
| `todos` | Los del proyecto. La primera vez pone «Cambio con revisión» y «Arreglar un error» | |
| `crear`, `cambiar`, `quitar` | Solo se guardan pasos que tienen sentido. Lo que ya va sigue con los suyos | `Pasos`, `Orden`, `YaEsta`, `ConSecreto` |
| `iniciar` | Abre el hilo y envía el primer paso. Si no se puede abrir, no queda nada | `Apagado`, `TextoVacio`, `Hilo` |
| `corridas`, `corrida` | Las que siguen y las últimas 30 que acabaron | |
| `aprobar` | Sigue, si la huella es la de lo que hay ahora | `Cambio`, `NoToca` |
| `corregir` | Vuelve a la última IA que no solo revisaba, con la nota de la persona o lo que dijo el comando | `NoToca` |
| `repetir`, `saltar` | Otra vez el paso detenido, o seguir sin él | `NoToca` |
| `detener`, `dejar` | Detiene lo que corre; o termina la corrida sin borrar nada | `NoToca` |
| `cerrar` | Corta los comandos al salir de la app | |

Cada `Pipeline` dice en `sin_parar` cuántos mensajes de IA hace como mucho antes de su primera parada, contando dos vueltas de revisión.

Avisa con `Corrida { proyecto }`. La pantalla relee.

## Cómo avanza

`PorEmpezar` → `Enviando` → `Trabaja` → el paso que viene. Un comando pasa por `Comprueba`; una parada, por `Espera`. Todo está en la tabla `corridas` antes de actuar. Escucha los avisos de `hilos` y, al abrir la app, retoma cada una donde iba.

## Dependencias

`nucleo` y el contrato `hilos`.

## Cómo apagarlo

En Ajustes, Herramientas. Apagado no se inicia ninguna; las que ya van se siguen viendo y terminan.

## Decisiones de diseño

En el [ADR 0026](../adr/0026-pipelines-lineales.md).
