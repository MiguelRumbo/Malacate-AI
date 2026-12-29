# 0049: El chat principal abre y dirige hilos

- Estado: aceptado
- Fecha: 2026-12-29
- Decisores: [MiguelRumbo] que se abran solos, con el plan a la vista y topes, y que junte la persona; [Claude] cómo se arma
- Afecta a: delegacion 0.7.0, hilos 0.22.0, proyectos 0.6.0, motores, app. Cambia el punto 7 del [ADR 0016](0016-servidor-de-ayudantes.md)

## Contexto y problema

La IA del chat principal solo podía proponer hilos. La persona los abría, los terminaba y avisaba al principal que ya estaban. Además, cada IA sabía de Malacate solo lo que decía la guía de las herramientas, y no consta que las cinco CLIs se la muestren al modelo.

## Opciones consideradas

1. Dejar la propuesta y quitarle clics.
2. Que la IA abra y dirija los hilos sin límites de la app, confiando en lo que se le explica.
3. Que los abra y dirija, con topes que aplica la app y un ajuste por proyecto.

## Decisión

La 3.

- **Ajuste por proyecto, `Reglas.hilos`:** `Solo` o `ConPermiso`. Un proyecto nuevo nace en `Solo`; uno de antes queda en `ConPermiso` hasta que la persona lo cambie.
- **Cuatro herramientas, solo del chat principal:** `abrir_hilos` (sustituye a `proponer_hilos`), `ver_hilos`, `escribir_a_hilo` y `detener_hilo`. El hilo que pide sale de la llave, como antes.
- **Topes de la app:** 5 hilos por turno; a la vez, los de Ajustes; seguir solo, 5 veces por cada mensaje de la persona.
- **Propone aunque esté en `Solo`** si trabaja en Plan o con un modelo de este equipo.
- **Dos partes no declaran el mismo archivo.** Se rechaza el plan completo. Es una ayuda: la IA puede tocar algo que no dijo, y eso se ve al juntar.
- **Entregan solos y el principal sigue una vez por tanda**, cuando ya no trabaja ninguno de los que espera. `hilos.debe` dice a quién espera; se borra antes de enviar el aviso, así que un cierre a la mitad puede perder un aviso, pero no repetirlo.
- **Si la persona detiene el principal, se detiene lo que abrió** y no se le vuelve a despertar por eso. Un hilo que ella detuvo no lo reanuda la IA.
- **Quién escribió cada mensaje se guarda** (`Autor`) y la conversación lo dice: `Encargo` y `Retoma` no son `Mensaje`.
- **El manual va en el mensaje**, no en el «system prompt» de cada CLI. Es igual para todas y vale tras un relevo. Se repite solo si cambia.

## Consecuencias

### Positivas

- La persona habla en un solo lugar y puede entrar a cualquier hilo.
- Los límites no dependen de que la IA lea el manual.

### Negativas

- Gasta más cuota: cada hilo es otra IA, y el principal gasta al revisar.
- El manual ocupa unos 600 tokens al empezar cada conversación.
- Un proyecto en Acceso completo abre hilos también en Acceso completo, sin que la persona los vea antes. El filtro de siempre sigue arriba.
