# 0046: OpenCode, con modelos de este equipo, y GitHub Copilot

- Estado: aceptado
- Fecha: 2026-12-26
- Decisores: [MiguelRumbo] agregar los dos y usar modelos locales y abiertos; [Claude] cómo se arman
- Afecta a: motores, aislamiento, reparto, consumo, capacidades, instrucciones, permisos, app

## Contexto y problema

Con tres IAs de paga, quedarse sin cuota en todas detiene el trabajo. MiguelRumbo quiere usar también modelos que corren en su equipo, otros modelos abiertos y su plan de GitHub Copilot, con el mismo trato que las demás: relevo, permisos y aislamiento.

## Opciones consideradas

1. Hablar directo con Ollama y con cada proveedor. Habría que construir un agente: leer, editar, ejecutar, compactar. Es rehacer lo que ya existe.
2. Abrir sus programas oficiales, como a las demás. OpenCode ya habla con los servidores locales y con decenas de proveedores; Copilot trae el suyo.
3. Copilot por dentro de OpenCode, sin su programa. Una pieza menos, pero la cuenta de GitHub quedaría en un programa ajeno a GitHub.

## Decisión

La 2. Los dos hablan ACP, el mismo protocolo de Antigravity: comparten el traductor (`acp.rs`) y cada uno pone solo lo suyo.

- **Local o de internet, a la vista.** `Modelo.local` dice si corre en este equipo. Se decide por la dirección a la que habla, no por su nombre, y uno que Ollama presta desde sus servidores no cuenta como local.
- **Malacate no elige a quién mandarle el proyecto.** Sin modelo elegido usa uno de este equipo, o el que la persona puso en OpenCode. Si no hay, no empieza.
- **El filtro va en todos los modos.** En OpenCode, con un plugin de Malacate que vive lo que dura el turno; en Copilot, con un gancho. Si no se puede confirmar que está puesto, el turno no empieza.
- **Encerradas salen solo a donde está su modelo.** `PorAbrir.servicios` lleva ese sitio. A OpenCode encerrado le llega la llave de un solo proveedor.
- **Malacate no guarda llaves.** Se entra con `opencode auth login` y `copilot login`.

## Consecuencias

### Positivas

- Un relevo puede terminar en un modelo propio, que no se agota.
- La próxima IA que hable ACP cuesta poco.

### Negativas

- Ninguna de las dos dice cuánto queda. El relevo se entera cuando se acaba.
- OpenCode no pregunta por un comando sin programa, como `> archivo`. Malacate le antepone uno que no hace nada (`sleep 0;`) para que pregunte, y lo quita al mostrarlo.
- Las conversaciones de OpenCode viven en una sola base: al cambiar el aislamiento a media conversación no se puede llevar una, y sigue con el paquete del relevo.
- Dependemos de lo que cada versión haga con sus ganchos. Por eso GitHub las prueba en Linux y en Windows 11, con un modelo de mentira, cuando cambia algo de los motores o del aislamiento.

## Enlaces

- [Módulo motores](../modulos/motores.md#opencode-y-copilot)
- [Guía](../guias/opencode-y-copilot.md)
