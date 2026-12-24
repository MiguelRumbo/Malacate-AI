# Lecciones aprendidas de Malacate AI

Errores, supuestos que fallaron y detalles que no estaban previstos, con la regla que los
evita. Reglas en `metodo:lecciones`. Al iniciar sesión se inyecta la **Regla** de cada lección
activa, así que escríbela en una línea que se pueda seguir sola.

Este archivo se edita (subir **Veces**, cambiar **Estado**); la historia queda en git y en
`docs/BITACORA.md`. Estados: `activa` · `promovida → <dónde>` · `obsoleta (<por qué>)`.


## L-0001 · Una carpeta pertenece a un solo proyecto
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** proyectos
- **Qué pasó:** El prototipo aceptaba dos proyectos sobre la misma carpeta, cada uno con reglas distintas.
- **Causa:** La unicidad no estaba en la base de datos.
- **Regla:** Haz única la ruta real en la base de datos, no solo en la pantalla.
- **Cómo detectarlo:** Prueba que registra la carpeta directa y por un enlace simbólico.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0002 · Los mensajes en espera son una cola
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** hilos
- **Qué pasó:** Un mensaje que esperaba cuota se perdía al enviar otro.
- **Causa:** Solo se miraba el último mensaje.
- **Regla:** Guarda los mensajes pendientes en una cola en disco y atiéndelos en orden.
- **Cómo detectarlo:** Prueba que envía tres mensajes sin cuota y espera tres respuestas.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0003 · Leer un repo ajeno puede ejecutar código
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** git
- **Qué pasó:** El prototipo corría `git status` con la configuración del repo.
- **Causa:** `core.fsmonitor` y otros ajustes ejecutan programas.
- **Regla:** Desactiva monitores, ganchos y programas externos en toda lectura de Git.
- **Cómo detectarlo:** Prueba con un repo cuyo `core.fsmonitor` crea un archivo testigo.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0004 · No sigas enlaces simbólicos al escribir
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** git
- **Qué pasó:** El prototipo escribía su historial siguiendo enlaces que podía poner el repo.
- **Causa:** Se usó la ruta sin resolver.
- **Regla:** Resuelve la ruta real y rechaza escribir fuera de la carpeta esperada.
- **Cómo detectarlo:** Prueba con un enlace que apunta fuera del proyecto.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0005 · El contexto ajeno se delimita
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** contexto
- **Qué pasó:** El texto de una acción entraba sin limpiar al paquete y podía crear secciones falsas.
- **Causa:** Se mezclaron datos e instrucciones.
- **Regla:** Delimita como dato todo texto que no escribió la persona.
- **Cómo detectarlo:** Prueba con una acción que contiene un encabezado del paquete.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]

## L-0006 · El encierro de una CLI se prueba, no se supone
- **Estado:** activa
- **Fecha:** 2026-12-23 · **Veces:** 1 · **Alcance:** proyecto · **Módulo:** motores
- **Qué pasó:** El modo de Codex «solo la carpeta» leía todo el disco y dejaba publicar en un remoto local.
- **Causa:** Se confió en el nombre del modo y no se midió qué permitía.
- **Regla:** Comprueba con comandos reales qué deja leer, escribir y publicar cada modo antes de ofrecerlo.
- **Cómo detectarlo:** `codex sandbox` con lecturas y escrituras fuera de la copia, sin gastar cuota.
- **Origen:** docs/BITACORA.md (2026-12-23) · [Claude]
