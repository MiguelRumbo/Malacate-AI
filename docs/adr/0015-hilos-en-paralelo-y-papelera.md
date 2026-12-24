# 0015: Hilos en paralelo y papelera

- Estado: propuesto por [Claude], 2026-12-24. MiguelRumbo pidió seguir con la etapa 2; lo que sigue es cómo
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] que cada hilo tenga su copia y que nada se pierda (RF-31, 36 y 43); [Claude] el resto
- Afecta a: contratos de git 0.4.0 e hilos 0.6.0

## Contexto y problema

Hasta el 1C, Malacate solo lee el repositorio y retoma copias que ya existían. Para trabajar en varios hilos tiene que crearlas, y para no llenar el disco, quitarlas. Otras apps han [borrado trabajo sin guardar](../investigacion/orquestadores.md#1-worktrees-visuales) en ese paso.

## Opciones consideradas para borrar

1. `git worktree remove`: pierde lo que Git no guardó.
2. Guardar antes un commit de respaldo: deja fuera lo que Git ignora, como `.env`, o lo mete al historial.
3. Mover la carpeta entera a una papelera.

## Decisión

La 3 para borrar, y además:

1. **Las copias viven en `~/Malacate/<proyecto>/<hilo>`**, con rama `hilo/<título-corto>`. Si la carpeta o la rama ya existen, se agrega `-2`, `-3`… Los nombres solo llevan `a-z`, `0-9` y `-`.
2. **Nacen del último commit** de la carpeta del proyecto. Lo que no esté guardado en Git no viaja, y se dice cuántos archivos son.
3. **Crear una copia no ejecuta nada del repositorio:** sin ganchos, filtros ni red. Con Git LFS, los archivos grandes quedan como referencias y se avisa.
4. **Archivar** solo esconde el hilo. **Borrar** mueve la copia a `~/Malacate/.papelera/`. **Vaciar** es lo único definitivo y solo funciona dentro de la papelera. La rama nunca se borra.
5. **Lo que no se puede mover no se borra:** otro disco, submódulos, o una copia que la persona bloqueó en Git.
6. **El resumen de un hilo es su última respuesta**, con sus archivos y su rama. Pedir otro gastaría cuota.
7. **Sin Git no hay hilos en paralelo:** ese proyecto conserva su chat principal.

## Consecuencias

### Positivas

- Lo borrado vuelve idéntico, también lo que Git ignora.
- La persona encuentra el trabajo en una carpeta con nombre, sin abrir la app.

### Negativas

- La papelera ocupa disco hasta que se vacía.
- Una copia nueva no trae `node_modules` ni `.env`: la IA tendrá que instalar, y faltarán claves locales.
- Una copia que no está en ninguna rama no se puede vaciar desde la app, porque sus commits se perderían.

## Enlaces

- [Módulo git](../modulos/git.md) y [módulo hilos](../modulos/hilos.md)
- [Plan de la etapa 2](../planes/2026-12-24-etapa-2-hilos.md)
