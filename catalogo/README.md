# Catálogo de modelos

`catalogo.json` dice qué nota sacó cada modelo, con qué esfuerzo, en qué prueba y cuánto gastó. Lo usa el [balanceador](../docs/modulos/balanceador.md).

- **De dónde salen los datos:** Arena ([arena.ai](https://arena.ai/leaderboard)), del conjunto [leaderboard-dataset](https://huggingface.co/datasets/lmarena-ai/leaderboard-dataset), con licencia [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Arena no avala Malacate.
- **Qué se cambió:** las notas de páginas web y de búsqueda se llevaron a la escala de Agent Arena, se redondearon, y se juntaron por modelo. En cada nota, `publicado` es el número original.
- **Cómo se arma:** `node catalogo/armar.mjs` baja lo de hoy; con `--muestras` usa lo guardado aquí, sin red. Las pruebas: `node --test catalogo/armar.test.mjs`.
- **Cómo se actualiza:** cada lunes, `.github/workflows/catalogo.yml` lo arma y lo deja en la rama `catalogo`. La app lo baja de ahí. Si un dato sale raro, el trabajo falla y se queda el anterior.

`muestras/` se copió a mano de las páginas públicas el 31 de diciembre de 2026; cada archivo dice de dónde.
