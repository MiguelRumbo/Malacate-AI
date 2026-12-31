# Documentación de Malacate AI

Índice. Debe caber en una pantalla. Cada módulo tiene su propio archivo.

## Mapa

- [Diseño del producto](specs/2026-12-23-malacate-design.md): qué es, etapas y decisiones que faltan
- [Calificación](calificacion.md): qué tan bien está cada función y qué sigue, al 24 de diciembre
- [Requisitos](requisitos.md): qué debe hacer y cómo se comprueba
- [Arquitectura](arquitectura.md) — dónde está cada cosa, módulos, contratos y patrones
- [Bitácora](BITACORA.md) — historial de trabajo y decisiones
- [Lecciones](LECCIONES.md) — errores e imprevistos, y la regla que los evita
- [Seguridad](seguridad.md) — datos, amenazas, controles, riesgos aceptados
- [ADRs](adr/) — decisiones estructurales; los últimos: [0006, permisos automáticos](adr/0006-permisos-automaticos.md), [0007, reparto y delegación](adr/0007-reparto-y-delegacion.md), [0008, aprendizaje continuo](adr/0008-aprendizaje-continuo.md), [0009, consumo local](adr/0009-consumo-local.md), [0010, sesiones y freno](adr/0010-sesiones-y-freno-en-la-app.md), [0011, dependencias de la ventana](adr/0011-dependencias-de-la-ventana.md), [0012, encierro de Antigravity](adr/0012-encierro-de-antigravity.md), [0013, relevo entre IAs](adr/0013-relevo-entre-ias.md), [0014, contexto y rescate](adr/0014-contexto-y-rescate.md), [0015, hilos en paralelo y papelera](adr/0015-hilos-en-paralelo-y-papelera.md), [0016, servidor de ayudantes](adr/0016-servidor-de-ayudantes.md), [0017, informes de consumo](adr/0017-informes-de-consumo.md), [0018, aprendizaje por hechos](adr/0018-aprendizaje-por-hechos.md), [0019, revisar cada hilo](adr/0019-revisar-lo-que-hizo-cada-hilo.md), [0020, GitHub](adr/0020-github-con-el-programa-oficial.md), [0021, vista previa](adr/0021-vista-previa-en-ventana-aparte.md), [0022, consumo anterior](adr/0022-consumo-anterior.md), [0023, varios repositorios](adr/0023-varios-repositorios.md), [0024, comparar a ciegas](adr/0024-comparar-a-ciegas.md), [0025, agentes](adr/0025-agentes-con-oficio.md), [0026, pipelines](adr/0026-pipelines-lineales.md), [0027, conectores](adr/0027-conectores-que-abre-malacate.md) y [0028, lecciones y ensayos](adr/0028-lecciones-y-ensayo-de-reglas.md), [0029, terminal y medidores](adr/0029-terminal-propia-y-medidores.md), [0030, agenda](adr/0030-agenda.md), [0031, una IA usa el navegador](adr/0031-una-ia-usa-el-navegador.md), [0032, banco de credenciales](adr/0032-banco-de-credenciales.md), [0033, lo que ya ofrecen las CLI](adr/0033-lo-que-ya-ofrecen-las-cli.md), [0034, respaldos y qué viajaría](adr/0034-respaldos-y-que-viajaria.md), [0035, la nube de una IA](adr/0035-mandar-a-la-nube-de-una-ia.md), [0036, permitir un programa y juntar un hilo](adr/0036-permitir-un-programa-y-juntar-un-hilo.md), [0037, instaladores](adr/0037-instaladores-y-publicacion.md), [0038, actualizaciones](adr/0038-malacate-se-actualiza.md), [0039, usar otras apps](adr/0039-una-ia-usa-la-ventana-de-otra-app.md), [0040, archivos de IA](adr/0040-archivos-de-ia-del-proyecto.md), [0041, consumo por skill y MCP](adr/0041-desglosar-el-consumo-por-lo-que-se-uso.md), [0042, aislamiento por el sistema](adr/0042-aislamiento-por-el-sistema.md), [0043, extensiones y Docker](adr/0043-extensiones-y-docker.md), [0044, bases de datos](adr/0044-bases-de-datos.md), [0045, permisos en dos capas](adr/0045-permisos-en-dos-capas.md), [0046, OpenCode y Copilot](adr/0046-opencode-y-copilot.md), [0047, licencia](adr/0047-licencia.md), [0048, Antigravity en Windows](adr/0048-antigravity-en-windows.md), [0049, el chat principal abre y dirige hilos](adr/0049-el-chat-principal-abre-y-dirige-hilos.md), [0050, Copilot en Windows](adr/0050-copilot-en-windows.md), [0051, leer los cambios de un hilo](adr/0051-el-chat-principal-lee-los-cambios-de-un-hilo.md), [0052, avisos del sistema](adr/0052-avisos-del-sistema.md), [0053, deshacer un turno](adr/0053-deshacer-un-turno.md), [0054, preparar la copia](adr/0054-preparar-la-copia-de-cada-hilo.md), [0055, vigilar un pull request](adr/0055-vigilar-un-pull-request.md), [0056, lo que GitHub no empezó](adr/0056-lo-que-github-no-empezo.md), [0057, medir la tarjeta de video](adr/0057-medir-la-tarjeta-de-video.md), [0058, seguir con la ventana cerrada](adr/0058-seguir-con-la-ventana-cerrada.md), [0059, la IA que entra puede leer la conversación completa](adr/0059-leer-la-conversacion-completa.md), [0060, un hilo puede empezar cuando acabe otro, desde lo que dejó](adr/0060-hilos-encadenados.md), [0061, compilar y probar van por turnos en toda la app](adr/0061-turnos-para-lo-pesado.md), [0062, lo que la persona escribe llega a la IA que trabaja, sin cortarla](adr/0062-la-conversacion-no-se-para.md), [0063, la IA del hilo cuenta sus cambios paso a paso, con fotos de antes y después](adr/0063-recorrido-de-los-cambios.md), [0064, las conversaciones de fuera entran como hilos, cada una solo a su proyecto](adr/0064-traer-conversaciones-de-fuera.md), [0065, lo que ya trae cada IA](adr/0065-lo-que-ya-trae-cada-ia.md), [0066, conectores de la cuenta](adr/0066-conectores-de-la-cuenta.md), [0067, quién manda](adr/0067-quien-manda.md), [0068, el tipo de trabajo elige la IA](adr/0068-el-tipo-de-trabajo-elige-la-ia.md), [0069, balanceador](adr/0069-balanceador-con-datos-publicados-y-uso-propio.md), [0071, lo de la cuenta se ve sin pedirlo](adr/0071-ver-lo-de-la-cuenta-sin-pedirlo.md)
- [Investigación](investigacion/) — [CLIs](investigacion/capacidades-cli.md), [virtudes de cada IA](investigacion/virtudes-ia.md), [Claude y OpenAI](investigacion/claude-openai.md), [IDEs](investigacion/ides.md), [orquestadores](investigacion/orquestadores.md), [aprendizaje continuo](investigacion/aprendizaje-continuo.md), [telemetría y precios](investigacion/telemetria.md), [Harness² y el aprendizaje](investigacion/2026-12-24-harness2-y-aprendizaje.md), [sesiones de nube](investigacion/2026-12-24-sesiones-de-nube.md), [prueba real con Trip-Rank](investigacion/2026-12-24-prueba-real-con-trip-rank.md), [prueba en Windows](investigacion/2026-12-25-prueba-windows-banco-simulado.md), [todo junto en Windows](investigacion/2026-12-25-pruebas-todo-junto-windows.md), [filtro sobre cada IA](investigacion/2026-12-25-filtro-sobre-cada-ia.md), [Antigravity en Windows](investigacion/2026-12-26-antigravity-en-windows.md), [T3 Code](investigacion/2026-12-29-t3-code.md), [elegir la IA sola](investigacion/2026-12-31-elegir-la-ia-sola.md), [datos para el balanceador](investigacion/2026-12-31-balanceador.md)
- [Planes](planes/) — [etapa 0](planes/2026-12-23-etapa-0-prueba-real.md), terminada; [etapa 1](planes/2026-12-23-etapa-1-continuidad.md), en curso; [etapa 2](planes/2026-12-24-etapa-2-hilos.md), en curso; [3](planes/2026-12-24-etapa-3-git-y-github.md), [4](planes/2026-12-24-etapa-4-capacidades.md) y [5](planes/2026-12-24-etapa-5-pipelines.md), propuestas; [6](planes/2026-12-24-etapa-6-alcance.md), solo alcance; [actualizaciones](planes/2026-12-25-actualizaciones.md), construido y usado: de la 0.2.0 a la 0.3.0 en Windows 11; [permisos en dos capas](planes/2026-12-25-permisos-en-dos-capas.md); [Antigravity en Windows](planes/2026-12-28-antigravity-en-windows.md), construido; [hilos automáticos](planes/2026-12-29-hilos-automaticos.md), en curso; [cinco mejoras de T3 Code](planes/2026-12-29-mejoras-de-t3.md), construidas y probadas con IAs reales en Windows 11; [buzón entre IAs](planes/2026-12-29-buzon-entre-ias.md), propuesta

## Módulos

| Módulo | Estado | Contrato | Doc |
|---|---|---|---|
| app | en construcción, corte 3A | no ofrece | [modulos/app.md](modulos/app.md) |
| nucleo | en construcción, corte 1A | sin contrato | [modulos/nucleo.md](modulos/nucleo.md) |
| proyectos | construido, corte 3C | 0.5.0 | [modulos/proyectos.md](modulos/proyectos.md) |
| hilos | construido con IAs simuladas, corte 5B | 0.32.0 | [modulos/hilos.md](modulos/hilos.md) |
| aislamiento | construido, Linux y Windows 11 | 0.3.0 | [modulos/aislamiento.md](modulos/aislamiento.md) |
| motores | en construcción, etapa 0–1 | 0.15.0 | [modulos/motores.md](modulos/motores.md) |
| credenciales | construido, probado con claves de mentira | 0.1.0 | [modulos/credenciales.md](modulos/credenciales.md) |
| cuotas | en construcción, corte 1B | 0.1.0 | [modulos/cuotas.md](modulos/cuotas.md) |
| reparto | construido, corte 2B | 0.5.0 | [modulos/reparto.md](modulos/reparto.md) |
| balanceador | construido, sin IAs reales | 0.1.0 | [modulos/balanceador.md](modulos/balanceador.md) |
| agentes | construido con IAs simuladas, corte 4C | 0.2.0 | [modulos/agentes.md](modulos/agentes.md) |
| delegacion | construido con IAs simuladas, cortes 2B y 4A a 4C | 0.10.0 | [modulos/delegacion.md](modulos/delegacion.md) |
| capacidades | construido con IAs simuladas, corte 4B | 0.7.0 | [modulos/capacidades.md](modulos/capacidades.md) |
| instrucciones | construido con IAs simuladas, en Linux | 0.1.0 | [modulos/instrucciones.md](modulos/instrucciones.md) |
| agenda | construido con IAs simuladas | 0.1.0 | [modulos/agenda.md](modulos/agenda.md) |
| terminal | construido, en Linux | 0.2.0 | [modulos/terminal.md](modulos/terminal.md) |
| consumo | construido, corte 3E | 0.5.0 | [modulos/consumo.md](modulos/consumo.md) |
| aprendizaje | construido, corte 2C | 0.2.0 | [modulos/aprendizaje.md](modulos/aprendizaje.md) |
| contexto | construido, corte 4A | 0.5.0 | [modulos/contexto.md](modulos/contexto.md) |
| permisos | en construcción, corte 4B | 0.14.0 | [modulos/permisos.md](modulos/permisos.md) |
| git | en construcción, corte 3B | 0.8.0 | [modulos/git.md](modulos/git.md) |
| github | en construcción, corte 3B | 0.4.0 | [modulos/github.md](modulos/github.md) |
| comparaciones | construido con IAs simuladas, corte 5B | 0.2.0 | [modulos/comparaciones.md](modulos/comparaciones.md) |
| pipelines | construido con IAs simuladas, corte 5A | 0.2.0 | [modulos/pipelines.md](modulos/pipelines.md) |
| navegador | en construcción, cortes 3D y 6A | 0.5.0 | [modulos/navegador.md](modulos/navegador.md) |
| nube | construido con una nube simulada, corte 6B; viene apagado | 0.1.0 | [modulos/nube.md](modulos/nube.md) |
| escritorio | construido, corte 6C; viene apagado | 0.1.0 | [modulos/escritorio.md](modulos/escritorio.md) |
| extensiones | construido con IAs simuladas | 0.1.0 | [modulos/extensiones.md](modulos/extensiones.md) |
| docker | construido, Linux y Windows; viene apagado | 0.1.0 | [modulos/docker.md](modulos/docker.md) |
| bases | construido, Linux; en Windows, PostgreSQL y SQLite; viene apagado | 0.1.0 | [modulos/bases.md](modulos/bases.md) |

Estados: `planeado` · `activo` · `apagado` · `deprecado`

## Guías

- [Seguir en la nube](guias/seguir-en-la-nube.md): qué toca, en qué orden y con qué reglas, para continuar sin esta computadora
- [Probar la rama](guias/probar-la-rama.md): abrir lo más nuevo con IAs simuladas, sin gastar
- [Probar todo junto](guias/probar-todo-junto.md): lo que trajeron los pull requests 16 a 20, en Linux y en Windows
- [Probar los archivos de IA](guias/probar-archivos-de-ia.md): detectar, interpretar y contar, sin gastar
- [Probar las extensiones](guias/probar-las-extensiones.md): Docker y bases de datos, con datos de prueba
- [Publicar una versión](guias/publicar-una-version.md): la llave que las firma y los pasos de cada una
- [Que una IA use otra app](guias/usar-otras-apps.md): Blender y las demás, con ratón o por su conector
- [Instalar las IAs e iniciar sesión](guias/instalar-las-ias.md): los comandos oficiales de cada una, en Windows y Linux, y OpenCode sin cuenta
- [Usar OpenCode y GitHub Copilot](guias/opencode-y-copilot.md): modelos de tu equipo, otros modelos abiertos y tu plan de Copilot
- [Aislar a las IAs](guias/aislamiento.md): qué necesita el equipo, cómo comprobarlo y AWS sin entregar las claves
- [Agregar un conector](guias/conectores.md): qué escribir y dónde va la clave
- [Entorno de trabajo con IA](guias/entorno-ia.md): plugins, skills y qué usar en cada fase
- [Propuesta visual del 24 de diciembre](../diseno/notas-visuales.md): láminas 29 a 36, ya dentro de `diseno/malacate.fig`; MiguelRumbo aprobó las figuras
- [Sistema visual](../.interface-design/system.md): colores, tipografía y componentes
