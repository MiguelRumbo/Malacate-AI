# 0038: Malacate se actualiza desde sus versiones de GitHub

- Estado: aceptado
- Fecha: 2026-12-25
- Decisores: [MiguelRumbo] que avise, baje y se actualice, con las versiones en el repositorio privado; [Claude→MiguelRumbo] cómo
- Afecta a: actualizaciones 0.1.0 (nuevo), github 0.3.0, ajustes 0.13.0, app, CI

## Contexto y problema

Cada versión había que buscarla en GitHub, bajarla e instalarla a mano ([ADR 0037](0037-instaladores-y-publicacion.md)). El repositorio es privado, así que la app no puede verlo sin una cuenta.

## Decisión

1. **`gh` baja, con la sesión de la persona.** Malacate sigue sin ver su clave.
2. **`tauri-plugin-updater` comprueba e instala.** Es el oficial de Tauri (MIT o Apache-2.0). Recibe lo ya bajado y no usa la red.
3. **La firma incluye el número de versión.** No se instala nada de otra firma, de otra versión ni anterior a la instalada.
4. **Se firma solo al publicar.** Un pull request arma lo mismo con una llave de un solo uso.
5. **Nada se instala solo.** La app avisa; la persona pulsa. Con una IA trabajando, pregunta antes.
6. **Sin módulo nuevo.** `github` busca y baja; la app instala, porque es lo único que se puede reemplazar a sí mismo.

## Opciones consideradas

- **Repositorio público solo para instaladores:** cualquiera se actualiza sin cuenta. Se puede cambiar después.
- **Una clave de GitHub dentro de la app:** cualquiera podría sacarla.
- **Bajar sin comprobar la firma:** quien entre a la cuenta de GitHub podría instalar lo que quiera en cada equipo.

## Consecuencias

- **Si se pierde la llave, las apps instaladas no podrán actualizarse más.**
- Solo se actualiza quien tenga acceso al repositorio y `gh` con sesión. Desde el 2026-12-28 el repositorio es público: basta `gh` con cualquier cuenta.
- La 0.1.0 no sabe actualizarse: la siguiente se instala a mano.
