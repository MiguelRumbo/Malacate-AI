# Con qué datos elegir IA, modelo y esfuerzo

- Fecha: 2026-12-31 · [Claude], para el [ADR 0069](../adr/0069-balanceador-con-datos-publicados-y-uso-propio.md)
- Sin gastar mensajes de ninguna IA: datos publicados y personas inventadas.

## Qué fuentes se pueden usar

| Fuente | Qué da | ¿Se puede copiar? |
|---|---|---|
| Arena, [leaderboard-dataset](https://huggingface.co/datasets/lmarena-ai/leaderboard-dataset) | Trabajos con herramientas, código, páginas web y búsqueda; por modelo y, en parte, por esfuerzo; gasto por trabajo | Sí, CC BY 4.0 |
| [arXiv 2610.34491](https://arxiv.org/abs/2610.34491) y su repositorio | Los mismos modelos con cada esfuerzo en 24 tareas | Sí, MIT. Son modelos anteriores: solo se usa la forma de la curva |
| Artificial Analysis | Índice por modelo y esfuerzo | No: sus términos no dejan republicar |
| Vals | Por oficio | No: todos los derechos reservados |
| DeepSWE | Código, con esfuerzo | No trae licencia |
| SWE-bench | Código | Solo sin fines comerciales |

En el catálogo solo entra lo de la primera. Las demás se pueden consultar en su sitio para contrastar.

## Qué tan firme es la jerarquía

| Trabajo | De dónde sale | Qué tan firme |
|---|---|---|
| Escribir, ordenar y arreglar código | Agent Arena, código: 15 modelos con su medida; el resto, de la general | Buena entre escalones; no distingue vecinos |
| Diseño visual | Code Arena, web: 44 | Buena. Mide qué página gusta más |
| General, planear, documentar | Agent Arena: 49 | Regular para planear: nadie lo mide aparte |
| Investigar | Search Arena: 12, del 19 de noviembre | Débil: se aparta 83 puntos de la general, y mide gusto |
| Revisar | Nada propio: se estima con código | Débil |

- **Entre escalones es firme; entre vecinos, no.** Las dudas son de 4 a 60 puntos. Menos de 30 no distingue a dos modelos.
- **El esfuerzo está poco medido.** Pares del mismo modelo contra su máximo: 1 en bajo, 4 en medio, 2 en alto y ninguno en muy alto. Lo demás es la curva del estudio. De los modelos más nuevos de Claude, Opus 5.6 solo tiene alto (y máximo en web), y Sonnet 5.6 solo máximo.
- **Más esfuerzo no es siempre mejor.** En el estudio, subirlo arregla unas tareas y rompe otras. Empezar bajo y subir tras un fallo comprobado salió mejor que ir siempre al máximo. Que el modelo elija su propio esfuerzo no dio ventaja constante.
- **El gasto** es la mediana en dólares de API por trabajo. En los más nuevos se dedujo de su gasto en código.

## Simulaciones

Personas inventadas: a cada una cada modelo le rinde distinto que en lo publicado, y ese desvío no lo sabe el balanceador. 300 trabajos cada una; solo se sabe cómo quedó el 60 %, y 1 de cada 10 de esas señales engaña. `cargo test -p balanceador --release simular -- --ignored --nocapture`.

Desvío de 80 puntos, 60 personas:

| Cómo se elige | Bien, primeros 100 | Bien, después | Gasto, después |
|---|---|---|---|
| Siempre Opus | 89.0 % | 88.7 % | 1.66 |
| Solo lo publicado | 81.8 % | 81.3 % | 0.84 |
| Con lo aprendido, lo publicado vale 3 | 83.8 % | 86.5 % | 1.40 |
| … vale 10 (elegido) | 84.2 % | 86.7 % | 1.36 |
| … vale 40 | 83.8 % | 86.0 % | 1.32 |

- **Solo con lo publicado se gasta la mitad y salen mal unos 7 trabajos más de cada 100** que con siempre Opus. Con el uso, la distancia baja a unos 2.
- Con desvíos de 140 puntos, aprender pasa a siempre Opus: 88.2 % contra 86.7 %, y gasta menos. Con 40, se queda 4 abajo.
- Entre 3 y 20 casi da igual. Se eligió 10, y no mover nada con menos de 3 casos propios, para que un tropiezo no cambie de IA.

**Con cuántas pruebas se afina.** 25 combinaciones, cuántos puntos queda la ganadora por debajo de la mejor posible, en 4 000 personas:

| Mensajes | Descartando pronto | Todas por igual | Sin probar |
|---|---|---|---|
| 16 | 60 | 65 | 67 |
| 32 | 59 | 65 | 67 |
| 64 | 56 | 65 | 67 |
| 128 | 46 | 63 | 67 |
| 512 | 20 | 53 | 67 |

Descartar pronto siempre gana, pero **32 mensajes mejoran poco**: sirven para ver qué combinación falla o no contesta. Para afinar de verdad hacen falta 128 o más. El uso diario enseña lo mismo sin gastar aparte.

## Qué no dice esto

- Las simulaciones usan la misma fórmula de acierto que el balanceador. Comparan formas de elegir; no predicen cuántos trabajos saldrán bien.
- Las 60 preguntas de muestra se comprobaron con Python y SQLite de verdad. Ninguna IA las ha contestado: no se sabe si separan bien a los modelos fuertes.
- La actualización semanal se ensayó en un repositorio local con las muestras. Desde esta máquina no se puede entrar al sitio de los datos: su primera bajada real está por verse.
- Las notas de código se copiaron de la página de Arena. Se supone que son las del conjunto abierto en su categoría de código.
