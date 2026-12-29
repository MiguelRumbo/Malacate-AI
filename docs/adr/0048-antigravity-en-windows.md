# 0048: Antigravity en Windows, sin encerrar y solo en Abierto

- Estado: aceptado
- Fecha: 2026-12-28
- Decisores: [MiguelRumbo] usarla en Windows, ofrecer Acceso completo y no abrirla fuera de Abierto; [Claude] cómo se arma
- Afecta a: aislamiento 0.4.0, motores 0.11.0, hilos, instrucciones, app. Cambia el [ADR 0012](0012-encierro-de-antigravity.md) solo en Windows

## Contexto y problema

El ADR 0012 pide encerrarla siempre, porque editaba sin consultar. En Windows no se puede: encerrada no alcanza su sesión. La 1.6.4 ya pregunta antes de editar o ejecutar, y corre un gancho antes de cada acción ([medido](../investigacion/2026-12-26-antigravity-en-windows.md)).

## Opciones consideradas

1. No ofrecerla en Windows.
2. Abrirla sin encerrar en cualquier proyecto. Rompería lo que promete Protegido.
3. Abrirla sin encerrar solo donde la persona eligió Abierto, con sus preguntas y el filtro de Malacate.

## Decisión

La 3.

- **Fuera de Abierto no se abre**, y se dice por qué. Malacate no cambia el aislamiento por su cuenta. Donde Windows no puede encerrar a ninguna IA, un proyecto sin elegir ya vale Abierto, y ahí sí trabaja.
- **Nunca se le quitan las preguntas.** En Acceso completo pregunta y contesta Malacate: si el filtro cayera, quedan ellas.
- **El filtro contesta que no ante cualquier falla.** Antigravity sigue de largo si su gancho falla, así que la orden termina siempre bien y con una respuesta.
- **A quién consulta va en el entorno del turno**, no en el archivo del gancho: dos hilos a la vez comparten ese archivo.
- **Si el proyecto trae ganchos, conectores o complementos** (`.agents` o `.agent`), no se abre salvo en Acceso completo. Los corre sin preguntar, no hay opción que lo apague y uno puede contestar que sí por la persona. Igual que Copilot.
- **Versión mínima 1.6.4.**
- **`Aislamiento::puede` recibe el proyecto**, `Proteccion.no_abren` lleva el motivo a la pantalla y `Motor::puede_en` lo lleva al relevo y al reparto.

En Linux no cambia nada.

## Consecuencias

### Positivas

- Se puede usar en Windows, con los cuatro modos.
- El relevo nunca la elige donde no puede trabajar.

### Negativas

- Sin bloqueo, un programa que ella ejecute alcanza lo mismo que la persona. Es igual que las demás en Abierto.
- Si el filtro cae, quedan sin revisar las lecturas del proyecto, su carpeta temporal y sus búsquedas en internet: ella no las pregunta.
- Dependemos de sus ganchos y sus preguntas. GitHub la prueba con una versión fija.
- Sus conversaciones en Malacate quedan aparte de las del `agy` de la persona.
