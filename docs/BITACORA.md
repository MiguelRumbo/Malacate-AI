# Bitácora de Malacate AI

Cronológica, append-only. Nuevas entradas al final. Toda decisión lleva `[quién]`.

Detalle mínimo del proyecto: **normal** (`breve` · `normal` · `detallado`). Sube a
`detallado` cuando se aprendió algo, es un proceso que alguien va a repetir, hubo un incidente
o una decisión con alternativas: no es lo mismo "hoy hice un pastel" que "hoy aprendí esta
receta" con sus pasos. Plantillas en `metodo:documentacion`.

Los imprevistos que dejan regla van a `docs/LECCIONES.md` y se enlazan aquí (`L-000N`).
Cuando supere ~2000 líneas, archivar en `bitacora/<año>-Q<n>.md` y dejar aquí índice + últimas.

---

## 2026-12-23: Inicio del proyecto y primer diseño visual

**Contexto:** el prototipo anterior mostró que se puede cambiar de IA sin perder el contexto. MiguelRumbo amplió la idea a un espacio de trabajo completo y abrió este repo.

**Hecho:**
- docs: diseño del producto, requisitos, arquitectura, siete módulos de las etapas 0 a 2, ADR 0001 a 0005, seguridad y lecciones heredadas del prototipo.
- Entorno: `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.claude/settings.json` con dev-stack y `.metodo/uso.json`.
- Diseño: seis pantallas, estados, sistema visual y una muestra en modo oscuro en `diseno/malacate.fig`.

**Decisiones:**
- [MiguelRumbo] Repo `MiguelRumbo/Malacate-AI`, que adopta el nombre propuesto por Claude.
- [MiguelRumbo] Módulos con contratos, para saber dónde está cada cosa → ADR 0001
- [MiguelRumbo] Empezar por el diseño visual en OpenPencil.

**Propuestas sin confirmar:**
- [Claude→MiguelRumbo] App nueva que rescata ideas del prototipo, no su código tal cual.
- [Claude→MiguelRumbo] Primer corte: etapas 0 a 2.
- [Claude→MiguelRumbo] ADR 0002 a 0005.
- [Claude→MiguelRumbo] Dirección visual: el hilo, los nudos y los colores de tintes.
- [Claude→MiguelRumbo] Comentarios `minimos`, bitácora `normal` y commits directos en `main` solo para `docs(bitacora)` y `chore`.

**Descartado:**
- Microservicios, plugins binarios propios y reconstruir todo el estado desde eventos: ver [arquitectura](arquitectura.md#patrones-de-diseño).

**Imprevistos:**
- El programa de OpenPencil no podía guardar en esta carpeta. Se usó su CLI sobre el archivo: ver [entorno](guias/entorno-ia.md#editar-las-pantallas).

**Pendientes:**
- [ ] Aprobar o ajustar el diseño del producto y el visual.
- [ ] Aclarar si la app se usará con código del trabajo.
- [ ] Elegir licencia antes de distribuir.
- [ ] Diseñar ventana angosta, foco de teclado y movimiento.

**Siguiente paso sugerido:** revisar las pantallas. Con el diseño aprobado, escribir el plan de la etapa 0.
