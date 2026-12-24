# 0026: Pipelines en línea, sobre un solo hilo

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] que haya pipelines (RF-60) y seguir con lo que se alcance; [Claude→MiguelRumbo] cómo se construyen
- Afecta a: pipelines 0.1.0 (nuevo), hilos 0.12.0, avisos 0.7.0, ajustes 0.8.0, app

## Contexto y problema

Repetir una forma de trabajar («una construye, otra revisa y yo decido») pide que algo lleve los pasos sin perderse si la app se cierra, sin publicar solo y sin dar vueltas gastando cuota.

## Decisión

1. **Una lista de hasta 12 pasos,** sin ramas. Clases: una IA, visto bueno, comando y publicar. El primero es de una IA y publicar va al final.
2. **Una corrida es un hilo con una copia.** Cada paso de IA es un mensaje a ese hilo; nadie escribe a la vez.
3. **Quién hace cada paso lo decide el reparto.** Quien construyó corrige lo suyo. Para que revise otra empresa, `hilos` ya dice quién construyó también dentro de un mismo hilo.
4. **Una revisión termina con «VEREDICTO: BIEN» o «CORREGIR».** Si pide corregir, vuelve a construir; después de dos vueltas pregunta. Las dos se cuentan entre todas las revisiones seguidas, hasta que decide la persona. Sin veredicto claro, también pregunta.
5. **Se aprueba lo que se ve.** El visto bueno lleva una huella del último evento, el texto y los cambios. Si algo cambió, se rechaza. El plan aprobado viaja palabra por palabra a quien construye.
6. **Publicar nunca es automático:** el paso lleva a la pantalla de publicar, con su propia confirmación.
7. **Cada corrida guarda sus pasos.** Cambiar el pipeline no la cambia.
8. **Se guarda antes de actuar.** Si la app se corta al enviar, al abrir se busca el mensaje en el hilo antes de enviarlo otra vez. Un paso terminado no se repite; un comando cortado espera a la persona.
9. **Viven en Malacate, no en el repositorio:** un repositorio ajeno no puede traer pasos.

## El comando

Lo escribe la persona y corre en la copia del hilo, con su consola, sin preguntar otra vez. Tiene 15 minutos y un tope de salida; se corta con todo lo que abrió. Solo se guarda y se envía a la IA el final de lo que escribió, sin secretos conocidos y como dato.

## Opciones consideradas

- **Un hilo por paso:** cada uno nacería sin los cambios del anterior, y habría que unirlos.
- **Ramas y ciclos:** difícil de leer y de detener. Las dos vueltas de la revisión cubren el caso común.
- **Que la IA corra las pruebas:** ya puede. El comando existe para no depender de lo que ella diga.

## Consecuencias

- El tercer pipeline del diseño, comparar dos IAs, ya está al abrir un hilo ([ADR 0024](0024-comparar-a-ciegas.md)).
- El comando ejecuta código que la IA pudo cambiar, como un script del proyecto. Es el mismo riesgo que ya tiene el modo Auto y está en [seguridad](../seguridad.md#riesgos-abiertos).
- Con IAs reales, cada corrida de «Cambio con revisión» gasta al menos tres mensajes.
