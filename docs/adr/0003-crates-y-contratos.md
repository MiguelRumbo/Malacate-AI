# 0003: Un crate por módulo y contratos aparte

- Estado: aceptado por MiguelRumbo el 2026-12-23
- Fecha: 2026-12-23
- Decisores: [Claude→MiguelRumbo]
- Afecta a: todos los módulos

## Contexto y problema

El método pide que un módulo solo vea el contrato de otro. En Rust, si el contrato vive dentro del módulo, usarlo obliga a depender de todo el módulo.

## Opciones consideradas

1. Un crate por módulo y un crate `contratos` con un archivo por módulo.
2. Un solo crate con carpetas y revisión manual.
3. Dos crates por módulo: contrato e implementación.

## Decisión

La 1. El compilador impide importar lo que no se declaró, y solo hay un crate extra. La 3 da lo mismo con el doble de paquetes.

## Consecuencias

### Positivas

- Para usar un módulo basta leer un archivo.
- Un import cruzado no compila.

### Negativas

- Cambiar `contratos` recompila todos los módulos.
- `contratos` puede volverse un cajón de sastre: solo admite tipos, servicios y eventos.

## Enlaces

- [Reglas de dependencia](../arquitectura.md#reglas-de-dependencia)
