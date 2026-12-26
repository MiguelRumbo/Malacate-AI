# Malacate se actualiza sola

[MiguelRumbo] pidió que la app avise de una versión nueva, la baje de GitHub y se actualice, sin buscar cada instalador. Eligió publicar en el repositorio privado.

**Estado:** aprobado por MiguelRumbo el 2026-12-25. Tareas 1 a 5 construidas, menos el dibujo en `diseno/`. La llave ya existe; falta la 6.

## Qué verá la persona

1. Al abrir, y cada seis horas, Malacate pregunta a GitHub si hay una versión nueva. No molesta si no hay red o sesión.
2. Si la hay, sobre «Consumo» aparece **«Actualización disponible»** con el número de versión. Al pulsarla se leen las novedades.
3. «Actualizar» la baja, comprueba la firma y pregunta antes de cerrar si una IA está trabajando.
4. En Windows la app se cierra, se instala y vuelve a abrir. En Ubuntu pide la contraseña del equipo.
5. En Ajustes: versión instalada, «Buscar ahora» y un interruptor para no buscar sola. Ahí se explica lo que falte, como iniciar sesión en `gh`.

Nunca se instala sin que la persona pulse «Actualizar».

## Cómo

| Parte | Decisión |
|---|---|
| Bajar | Con `gh`, desde el módulo `github`. Malacate no ve ni guarda la clave de GitHub (RNF-02) |
| Verificar e instalar | `tauri-plugin-updater`, el oficial. Se le dan los datos y el archivo ya bajados: no usa la red |
| Firmar | En el paso que publica, con `tauri signer sign --app-version`. Los pull requests ensayan con una llave de un solo uso |
| Saber qué hay | Un `latest.json` en cada versión, con número, novedades y firmas |

Si la firma no coincide, o es de otra versión, no se instala nada. No se vuelve a una versión anterior.

## Tareas

| # | Tarea | Módulos | Cómo se comprueba |
|---|---|---|---|
| 1 | Requisito RF-85, ADR 0038 (dependencia nueva y cambio de contrato) y amenazas en `seguridad.md` | docs | Lectura |
| 2 | Buscar la última versión y bajarla, con su propia hora límite | contratos, github | Con un `gh` simulado: hay, no hay, sin sesión, sin permiso, a medias |
| 3 | Verificar e instalar; cerrar los hilos antes, como al cerrar la ventana | app | Rechaza un archivo cambiado, una firma ajena y una versión anterior |
| 4 | Aviso, novedades y Ajustes, con su dibujo en `diseno/` | app | Pruebas de pantalla, teclado y contraste |
| 5 | Firmar y crear `latest.json` al publicar | CI | El pull request arma `latest.json` con una llave de prueba |
| 6 | Publicar la 0.2.0 (la 0.1.1 nunca salió) y después la que siga | CI | **En la computadora de MiguelRumbo, pasar de la 0.2.0 a la que siga con el botón** |

## Lo que hace falta de MiguelRumbo

1. Unir antes el [pull request de Windows](https://github.com/MiguelRumbo/Malacate-AI/pull/14): sin él, la versión nueva saldría con Git roto.
2. Iniciar sesión en `gh`.
3. Crear la llave de firma y guardarla en GitHub, con los comandos que se le darán. **Guardar una copia fuera de la computadora:** si se pierde, las apps instaladas ya no se podrán actualizar.
4. Instalar la 0.2.0 a mano. Es la última vez.

## Límites

- Solo se actualiza quien tenga acceso al repositorio. Para compartir la app con más gente habría que publicar los instaladores en un lugar público.
- `gh` no informa el avance: dirá «Bajando…», sin porcentaje.
- Con GitHub apagado en Ajustes no se buscan versiones.
- El aviso de Windows de «autor desconocido» no se quita: es otra firma, de pago.
- En Ubuntu el actualizador trae la instalación de `.deb` en su código, pero falta probarla.
