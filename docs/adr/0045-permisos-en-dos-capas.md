# 0045: Permisos en dos capas

- Estado: aceptado
- Fecha: 2026-12-25
- Decisores: [MiguelRumbo] las dos capas; [Claude→MiguelRumbo] cómo se arman; aprobado por MiguelRumbo
- Afecta a: permisos, motores, delegacion, aislamiento, hilos, app
- Reemplaza a [0010](0010-sesiones-y-freno-en-la-app.md) en Auto, y cambia el «Sin freno» de [0006](0006-permisos-automaticos.md)

## Contexto y problema

Hoy Malacate apaga el criterio de cada IA y contesta por su lista de comandos conocidos. Lo que no reconoce lo pregunta: en Windows, casi todo. En Sin freno desaparecen la IA que pregunta y la lista.

MiguelRumbo quiere los permisos propios de cada IA abajo y un filtro de Malacate encima.

## Opciones consideradas

1. Seguir igual y enseñarle PowerShell a la lista. Arregla parte de las preguntas; la IA sigue sin usar su criterio.
2. Usar el modo de cada IA y quitar la lista. Ningún modo garantiza que publicar o borrar se pregunte.
3. Usar el modo de cada IA y poner encima un filtro corto que nunca se apaga.

## Decisión

La 3.

- **Capa de la IA:** decide lo cotidiano con su propio modo.
- **Capa de Malacate:** un hook `PreToolUse` consulta a `permisos` antes de cada acción, en todos los modos. Solo detiene la lista fija y los frenos de la persona.
- **Lo que no se entiende pasa** a la capa de la IA, salvo un comando que esconde lo que hace (codificado, armado al vuelo o bajado y corrido al momento): ese pregunta.
- **Si el filtro no puede contestar, la acción no corre.** Si no se puede confirmar que está puesto, el turno no empieza.

El aislamiento sigue siendo la pared: el filtro lee comandos, no lo que un programa hace por dentro.

## Consecuencias

### Positivas

- Menos preguntas, y las que quedan son las importantes.
- «Acceso completo» conserva el filtro; hoy no lo tiene.

### Negativas

- **Se invierte la regla para lo desconocido:** hoy pregunta, y pasaría a decidirlo la IA. Un comando raro que publique podría no verse.
- Codex deja pasar la acción si el filtro truena o se tarda. Se reduce, no se elimina.
- Dependemos de los hooks de cada CLI. Una versión nueva puede cambiarlos: hay que probarlos al actualizar.
- El revisor propio de una IA puede equivocarse, y Claude bloquea sin preguntarle a la persona.

## Enlaces

- [Plan](../planes/2026-12-25-permisos-en-dos-capas.md)
- [Lo que se probó](../investigacion/2026-12-25-filtro-sobre-cada-ia.md)
- [Módulo permisos](../modulos/permisos.md)
