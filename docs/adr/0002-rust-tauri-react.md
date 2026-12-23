# 0002: Rust, Tauri y React

- Estado: aceptado por MiguelRumbo el 2026-12-23
- Fecha: 2026-12-23
- Decisores: [Claude→MiguelRumbo]
- Afecta a: toda la app

## Contexto y problema

La app abre procesos, vigila archivos, guarda datos locales y muestra conversaciones largas. Debe correr en Linux y Windows. Quien la dirige no programa, así que las herramientas deben atrapar la mayor cantidad posible de errores.

## Opciones consideradas

1. Rust con Tauri 2 y pantalla en React y TypeScript.
2. Electron con todo en TypeScript.
3. Todo en Rust, también la pantalla.

## Decisión

La 1. El compilador de Rust atrapa muchos errores que aquí nadie vería leyendo código, y el prototipo ya comprobó que la combinación arranca en Linux. React tiene los componentes que un chat con diferencias de código necesita.

## Consecuencias

### Positivas

- Fronteras entre módulos que revisa el compilador.
- Instalador más ligero que con Electron.

### Negativas

- Dos lenguajes y tipos que mantener iguales; por eso se generan desde los contratos.
- Tauri usa el navegador del sistema: hay que probar la pantalla en Linux y en Windows.
- Compilar Rust es más lento.

## Enlaces

- [Arquitectura](../arquitectura.md)
