# Módulo `proyectos`

- Estado: planeado
- Contrato: `crates/contratos/src/proyectos.rs` · versión 0.1.0 (borrador)
- Código: `crates/modulos/proyectos/` · pantalla: `app/src/modulos/proyectos/`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-23; falta aprobación

## Propósito

Guarda qué carpetas son proyectos y qué reglas tiene cada uno. Es la única fuente sobre qué IAs están permitidas.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `registrar` | carpeta, nombre | `Proyecto` | `CarpetaEnUso`, `CarpetaInvalida` |
| `listar` | nada | lista de `Proyecto` | ninguno propio |
| `reglas` | id de proyecto | `Reglas`: IAs permitidas y su orden, relevo automático, tope de hilos | `NoExiste` |
| `cambiar_reglas` | id, `Reglas` | `Reglas` | `NoExiste`, `ReglaInvalida` |
| `archivar` | id | nada | `NoExiste`, `HilosActivos` |

### Eventos que emite

| Evento | Contiene | Cuándo |
|---|---|---|
| `proyecto.registrado` | id, nombre | se agrega un proyecto |
| `proyecto.reglas_cambiadas` | id, `Reglas` | cambian sus reglas |

### Puertos que necesita

`RepositorioProyectos` (SQLite, en este módulo).

## Dependencias

- Del núcleo: base de datos, eventos, errores.
- De otros contratos: ninguno.

## Cómo apagarlo

No se apaga: es parte del corazón de la app.

## Flujo principal

1. La persona elige una carpeta.
2. Se resuelve su ruta real, sin enlaces simbólicos.
3. Si ya es de otro proyecto, se rechaza.
4. Se guarda con solo una IA permitida; las demás las agrega la persona.

## Decisiones de diseño

- La ruta real es única en la base de datos, no solo en la pantalla: dos proyectos sobre la misma carpeta permitirían saltarse la lista de IAs.
- Archivar nunca borra archivos del proyecto.

## Cómo probarlo

RF-10 y RF-11. Incluye el caso de llegar a la misma carpeta por un enlace simbólico.

## Pendientes y riesgos

- Definir qué pasa si la carpeta se mueve.
