# 0011: Dependencias de la primera ventana

- Estado: aceptado por MiguelRumbo el 2026-12-23
- Fecha: 2026-12-23
- Decisores: [Claude→MiguelRumbo]
- Afecta a: nucleo, app

## Contexto y problema

La etapa 0 solo usa `serde`. La ventana y la base local necesitan piezas de otros. Cada una se mantiene, se actualiza y puede traer fallos, así que se eligen pocas.

## Decisión

| Pieza | Para qué | Licencia |
|---|---|---|
| `tauri`, `tauri-build` 2.13 y 2.8 | la ventana ([ADR 0002](0002-rust-tauri-react.md)) | MIT o Apache-2.0 |
| `tauri-plugin-dialog` 2.9 | elegir la carpeta con el diálogo del sistema | MIT o Apache-2.0 |
| `rusqlite` 0.44, con SQLite incluido | base local ([ADR 0004](0004-registro-de-eventos.md)) | MIT |
| `ts-rs` 12, solo en pruebas | generar los tipos de la pantalla desde los contratos | MIT |
| `react` 19, `vite` 8, `typescript` 7 | la pantalla | MIT y Apache-2.0 |
| `react-markdown` 10 y `remark-gfm` 4 | mostrar la respuesta con formato, sin HTML crudo | MIT |
| `lucide-react` 1 | iconos del diseño | ISC |
| Schibsted Grotesk y Commit Mono (`@fontsource`) | tipografías sin internet | OFL-1.1 |
| `vitest` 5 y `@testing-library/react` 16, solo en pruebas | probar la pantalla | MIT |

En Ubuntu hace falta además `libwebkit2gtk-4.1-dev`: 102 paquetes, unos 31 MB de descarga.

No entran `tokio` (bastan hilos del sistema), una biblioteca de estado ni un marco de estilos: los tokens son variables de CSS.

## Consecuencias

- Las versiones quedan fijas en `Cargo.lock` y `package-lock.json`; se instala con `npm ci`.
- Hay versión 3 de Tauri en prueba. Se usa la 2, que es la estable.
- Antes de cerrar el corte se auditan con `npm audit` y `cargo audit`.
