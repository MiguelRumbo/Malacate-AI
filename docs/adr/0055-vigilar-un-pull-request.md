# 0055: Un hilo puede quedar encargado de su pull request

- Estado: aceptado
- Fecha: 2026-12-29
- Decisores: [MiguelRumbo] que exista; [Claude] cómo se arma
- Afecta a: agenda 0.2.0, hilos 0.26.0, github

## Contexto y problema

Después de publicar, las comprobaciones de GitHub tardan minutos. Si algo falla, la persona se entera cuando vuelve a mirar y tiene que contárselo a la IA.

## Opciones consideradas

1. Que GitHub avise a Malacate: haría falta un servidor propio.
2. Que la IA se quede esperando: gasta cuota sin hacer nada.
3. Que Malacate pregunte cada tanto y le escriba al hilo solo si hay algo que arreglar.

## Decisión

La 3, en `agenda`, que ya es dueña de lo que empieza solo.

- **Se enciende por pull request**, y solo si está abierto y salió de la rama de un hilo de este equipo. Nunca uno de otra cuenta.
- **Mira cada 5 minutos**, con Malacate abierta. Preguntar no gasta cuota de IAs.
- **Le escribe si falla una comprobación, si choca o si piden cambios.** Una vez por problema, cuando ya acabaron las demás comprobaciones y solo si el hilo está listo: no interrumpe ni reanuda uno detenido.
- **Hasta 3 veces por pull request.** Después sale en «Te necesita». Encenderlo otra vez empieza la cuenta.
- **No une ni publica.** El hilo corrige y guarda en su copia; publicar pasa por los permisos de siempre. Nunca trabaja en Sin freno.
- **Lo que viene de GitHub va citado, sin secretos y como dato.** En un repositorio público no se le pasa a la IA lo que alguien escribió al pedir cambios: lo lee la persona.
- Se apaga solo al unirse o cerrarse, o si el hilo se archiva o se borra. También con el interruptor de la agenda.

## Consecuencias

- Con Malacate cerrada no vigila. Al abrirla, mira.
- No le pasa el registro de la comprobación que falló, solo su nombre: la IA la repite en su copia.
