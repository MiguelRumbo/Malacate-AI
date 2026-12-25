# Seguir el desarrollo sin esta computadora

Para una sesión de Claude Code en la nube, o cualquier otra que empiece sin haber visto las conversaciones anteriores. Todo lo que necesita está en el repositorio.

## Texto para empezar

Se pega tal cual en una sesión nueva sobre este repositorio:

```text
Sigue el desarrollo de Malacate AI. Lee AGENTS.md y docs/guias/seguir-en-la-nube.md y haz lo que dice la guía.
Empieza por la rama de trabajo más reciente y por el «Estado para retomar» del plan que esté en curso.
No unas ningún pull request, no uses IAs reales y no gastes dinero. Sube cada pieza terminada.
Al acabar, dime en español sencillo qué quedó hecho, qué comprobaste y qué necesitas de mí.
```

## Qué toca, en orden

| # | Trabajo | Plan | ¿Se puede en la nube? |
|---|---|---|---|
| hecho | Corte 2A, hilos propios | [etapa 2](../planes/2026-12-24-etapa-2-hilos.md) | sí, con IAs simuladas |
| hecho | Corte 2B, reparto y ayudantes | [etapa 2](../planes/2026-12-24-etapa-2-hilos.md) | sí, con IAs simuladas |
| hecho | Corte 2C, consumo y aprendizaje | [etapa 2](../planes/2026-12-24-etapa-2-hilos.md) | sí, con IAs simuladas |
| hecho | Etapa 3 completa: revisar cambios, GitHub, varios repositorios, vista previa y consumo anterior | [etapa 3](../planes/2026-12-24-etapa-3-git-y-github.md) | sí, simulada |
| hecho | Etapa 4 completa: memoria, agentes, conectores y skills | [etapa 4](../planes/2026-12-24-etapa-4-capacidades.md) | sí, con IAs simuladas |
| hecho | Etapa 5 completa: pipelines y comparar dos IAs | [etapa 5](../planes/2026-12-24-etapa-5-pipelines.md) | sí, con IAs simuladas |
| hecho | Lo que MiguelRumbo aprobó el 24 de diciembre: terminal, medidores, agenda, lecciones y ensayos ([lista](#aprobado-el-24-de-diciembre)) | varios | sí, con IAs simuladas |
| 4 | Etapa [6](../planes/2026-12-24-etapa-6-alcance.md) y el teléfono, que va al final | solo alcance | no todavía |

Las etapas 3 a 5 están en la rama `feat/etapas-3-en-adelante`, sin unir y sin pull request. Para verla: [probar la rama](probar-la-rama.md).

Se queda en la computadora de MiguelRumbo: probar el 1C y la etapa 2 con IAs reales, los diálogos para elegir archivos, y Windows 11 ([C8](../planes/2026-12-23-etapa-1-continuidad.md)).

## Ramas y pull requests

- La etapa 2 ya está en `main`; de la 3 a la 5, en `feat/etapas-3-en-adelante`, sin unir. Una rama nueva sale de `main`; si depende de otra sin unir, se apila sobre ella.
- Antes de crear una rama, `git fetch` y mirar si ya existe: otra sesión pudo empezarla. **Una sola sesión por rama.**
- Un pull request en borrador por corte, hacia la rama anterior; hacia `main` si esta ya se unió.
- **Los controles de GitHub corren en todo pull request**, apunte a donde apunte.
- **Nadie une sin el sí de MiguelRumbo**, ni activa la unión automática. Tampoco subida forzada ni borrar ramas.

## Cómo se trabaja cada pieza

1. Leer el plan, el documento del módulo y las lecciones activas.
2. Prueba que falla, código mínimo, documento del módulo en el mismo commit.
3. Correr todo antes de subir:

```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked
```

```bash
npm --prefix app run tipos && npm --prefix app test && npm --prefix app run build
```

4. Marcar la casilla, poner al día «Estado para retomar» y **subir**. Lo que no se sube se pierde al cerrarse la sesión.
5. Al cerrar el corte: entrada en la [bitácora](../BITACORA.md) y auditoría de seguridad si tocó permisos, Git, red o archivos.

Si el límite se acerca, no se empieza otra pieza: se deja la actual subida, aunque sea a medias en un commit que diga qué falta.

## Lo que decide la sesión y lo que no

- **Decide sola** lo que el plan deja abierto y se puede cambiar después. Lo anota en la bitácora con `[Claude]`.
- **Se detiene en esa pieza y sigue con otra** si hace falta una dependencia nueva, gastar dinero o cuota de otra IA, una cuenta, aceptar un riesgo de seguridad o contradecir un ADR. Lo anota en «Necesito de MiguelRumbo», abajo.

## Preparar el entorno de nube

Se hace una vez en claude.ai/code, en los ajustes del entorno. Red: **Limited**, con los gestores de paquetes permitidos. Script de preparación:

```bash
set -e
apt-get update
apt-get install -y --no-install-recommends bubblewrap xdg-dbus-proxy libwebkit2gtk-4.1-dev
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy
rustup default 1.100.1
```

Sin claves ni variables: no hacen falta. Las pruebas del encierro abren `bwrap` de verdad; si el entorno no lo permite, fallan ahí y se confirman con los controles de GitHub. **No se saltan ni se borran.**

## Límites de uso

- Una sesión de nube gasta **el mismo límite del plan** que la computadora, según la [documentación](https://code.claude.com/docs/en/claude-code-on-the-web). Agotado aquí, también lo está allá hasta que se reinicie.
- Para seguir después del reinicio con la computadora apagada: una [tarea programada en la nube](https://code.claude.com/docs/en/routines), con el texto de arriba y una hora posterior al reinicio. Puede correr una vez o repetirse.
- Claude Duet usa también los límites del plan, según su [ayuda](https://support.claude.com/en/articles/17631495-get-started-with-claude-duet). Puede abrir una sesión de Claude Code; ninguna de sus páginas que se leyeron dice que programe por su cuenta en un repositorio.

Consultado el 2026-12-24.

## Aprobado el 24 de diciembre

- [x] Conectores sin guardar claves.
- [x] «El mismo resultado» en un pipeline son los mismos pasos, paradas y comprobaciones.
- [x] Guardar por qué ganó una IA al comparar, solo si lo aprueba.
- [x] Ensayar una regla antes de dejarla fija; cada ensayo gasta dos trabajos.
- [ ] Leer sus registros viejos de Claude y Codex: solo números. Ya está construido (3E); están en su PC, así que lo pulsa ahí ([cómo](probar-la-rama.md#tu-consumo-de-antes)).
- [x] Una librería para escribir en la terminal. Fueron dos piezas ([por qué](../adr/0029-terminal-propia-y-medidores.md)).
- [x] Una librería para medir CPU y memoria en Windows y macOS. Falta verla en esos sistemas.
- [x] La Agenda de la lámina 34 ([reglas](../adr/0030-agenda.md)).

## Necesito de MiguelRumbo

- [ ] Probar «Agregar archivos» en la ventana.
- [ ] Un sí para probar el 1C con IAs reales (hasta 13 mensajes). El PR 7 ya está unido, sin esa prueba.
- [ ] Decir si tiene una computadora con Windows 11, o si se usa una máquina virtual.
- [x] Las figuras de los agentes: aprobadas el 24 de diciembre.
- [ ] Probar la rama y decir qué cambiar de las demás pantallas ([guía](probar-la-rama.md)).
- [ ] Abrir `diseno/malacate.fig` en OpenPencil: no se pudo abrir en la nube ([qué mirar](probar-la-rama.md#el-archivo-de-diseño)).
- [ ] Decir si se abre el pull request de `feat/etapas-3-en-adelante`. Lo dejó para después de validar en su PC.
- [ ] Un repositorio de GitHub de prueba, para publicar y unir de verdad. Después de validar en su PC.
- [ ] Un sí para probar con IAs reales las etapas 3 a 5: unos 30 mensajes en total. Después de validar en su PC.
- [ ] Decir con qué conector real quiere probar primero ([guía](conectores.md)). Los que solo dan una dirección de internet pedirían una librería nueva.
- [ ] **Teléfono:** abrir Malacate a la red de la casa. Lo dejó pendiente el 24 de diciembre, ya explicado.
- [ ] Aceptar o cambiar los [riesgos abiertos](../seguridad.md#riesgos-abiertos).
