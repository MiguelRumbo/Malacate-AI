# Módulo `balanceador`

- Estado: construido, sin probar con IAs reales
- Contrato: `crates/contratos/src/balanceador.rs` · versión 0.1.0
- Código: `crates/modulos/balanceador/` · datos: [`catalogo/`](../../catalogo/README.md) · pantalla: `app/src/modulos/reparto/Balance.tsx`
- Propuesto por: [Claude→MiguelRumbo], 2026-12-31; falta aprobación ([ADR 0069](../adr/0069-balanceador-con-datos-publicados-y-uso-propio.md))

## Propósito

Ordena IA, modelo y esfuerzo para cada trabajo. Usa pruebas publicadas, el gasto, la cuota que queda y lo que ya le salió bien a la persona.

## Contrato

### Servicios que expone

| Método | Recibe | Devuelve | Errores |
|---|---|---|---|
| `ordenar` | `Peticion`: tipo, nivel, modelos de cada IA, lo gastado y las familias aparte | `Opcion` de mejor a peor, con nota, duda, sustento, gasto, casos propios y por qué | ninguno: sin datos, vacío |
| `estado` | nada | fecha del catálogo, pruebas con su fuente y cuántos modelos | ninguno |
| `actualizar` | nada | si había uno más nuevo | `NoSePudoBajar`, `CatalogoInvalido`, `Fallo` |
| `planear` | proyecto y tope | qué se probaría y con cuántos mensajes; no manda nada | `Fallo` |
| `afinar` | proyecto y tope | lo que contestó cada combinación | `Ocupado`, `Fallo` |
| `detener` | nada | nada | ninguno |

`Puntos` convierte los cinco factores en un `Nivel`.

### Eventos que emite

`Afinando`, con los mensajes que van.

### Puertos que necesita

| Puerto | Lo implementa |
|---|---|
| `Aprendizaje`: `rendido` y `anotar_prueba` | [`aprendizaje`](aprendizaje.md) |
| `Proyectos`: `obtener` | [`proyectos`](proyectos.md) |
| `Motor` | [`motores`](motores.md), solo para la prueba |
| Bajar el catálogo | [`github`](github.md), que se lo da la app |

## Cómo apagarlo

`Reglas.balance.encendido`, por proyecto. Apagado, eligen las reglas de fábrica y el orden, como antes. Un modelo que no está en el catálogo ni tiene familia ahí no se propone; si ninguno está, también deciden ellas.

## Flujo principal

1. `hilos` arma la petición con el nivel del envío, o el que suele pedir su tipo.
2. Se reconoce cada modelo aunque cada programa lo escriba distinto (`nombre.rs`).
3. Se le da nota (`notas.rs`), se suma lo aprendido y se compara con lo que pide el nivel.
4. `hilos` se queda con lo mejor de cada IA y empresa y se lo pasa a `reparto`, que decide.

## Cómo probarlo

`cargo test -p balanceador`, sin red ni cuota. Las tablas de la [investigación](../investigacion/2026-12-31-balanceador.md) salen con `-- --ignored --nocapture`.

Cubre RF-128 (catálogo y nombres), RF-129 (niveles), RF-130 (la tabla de siempre con Claude, la cuota, Fable), RF-131 (el uso cambia el orden y acierta más) y RF-132 (la ronda descarta pronto, no pasa del tope, sin cuota no cuenta como mal).

## Pendientes y riesgos

- Nadie ha corrido la prueba con IAs reales.
- El gasto en dólares puede no parecerse a lo que gasta cada suscripción.
- Si Arena cambia el nombre de sus columnas, el trabajo semanal falla y se sigue con el catálogo anterior.
