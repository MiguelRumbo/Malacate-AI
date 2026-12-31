# 0067: Qué regla vale cuando Malacate y los archivos se contradicen

- Estado: propuesto
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] saber cuál se respeta, «si la regla de malacate o la de Claude.md»; [Claude] cómo se enseña y el modo nuevo
- Afecta a: instrucciones 0.2.0, motores 0.12.0, hilos, app

## Contexto y problema

En «Archivos de IA» cada regla tiene su interruptor, pero **apagarla no se la quitaba a Claude**: Claude carga `CLAUDE.md` completo por su cuenta. La pantalla no lo decía.

Se probó con Claude Code 2.1.358 y un modelo de mentira:

| Se contradicen | Qué pasa |
|---|---|
| Los ajustes de Claude permiten, Malacate está en Preguntar | Malacate pregunta |
| Los ajustes de Claude prohíben, Malacate permite | No se hace |
| Un gancho de un plugin permite, Malacate dice que no | No se hace |
| `CLAUDE.md` dice que sí, Malacate tiene un freno | Malacate se detiene y pregunta: el freno mira la acción, no lo que la IA leyó |
| `CLAUDE.md` dice una cosa y lo encendido en Malacate otra | Las dos son texto. **Decide el modelo**, y Claude presenta su archivo diciendo que está por encima de lo demás |

En lo que se **hace** gana siempre lo más estricto. En lo que se **dice** no había quien ganara.

## Opciones consideradas

1. **Solo explicarlo.** No resuelve la duda en el caso que importa.
2. **Editar `CLAUDE.md`.** Malacate no toca esos archivos (ADR 0040).
3. **Decirle a la IA cuál vale.** Ayuda, pero es más texto.
4. **Que la CLI no cargue el archivo** y Malacate le dé solo lo encendido.

## Decisión

La 3 siempre, y la 4 cuando la persona la elige, por proyecto, en «Quién manda»:

- **Cada archivo completo**, como hasta ahora y de fábrica. Lo apagado que Claude lee de todos modos dice «Apagada, pero Claude la sigue leyendo en CLAUDE.md».
- **Solo lo que enciendas aquí.** Claude se abre sin los `CLAUDE.md` del proyecto, los de sus subcarpetas, los que suman con `@` ni `.claude/rules`. Recibe de Malacate lo encendido. Así no hay dos versiones.

Codex y OpenCode ya se abrían sin los archivos del proyecto: para ellas siempre vale lo encendido.

## Consecuencias

- Con «Solo lo que enciendas aquí» y nada encendido, las IAs no reciben ninguna instrucción de los archivos. La pantalla lo avisa.
- Una regla que la interpretación no recogió deja de llegar. Por eso no es lo de fábrica.
- **Copilot y Antigravity cargan sus archivos igual.** Copilot ignora la opción que lo evitaría cuando la abre otro programa (1.0.129). La pantalla lo dice si están en el proyecto.
- El `~/.claude/CLAUDE.md` de la persona sigue valiendo en los dos modos: es suyo y para todos sus proyectos. Sale en «Lo que ya trae Claude».
- Una IA todavía puede abrir `CLAUDE.md` como cualquier otro archivo. Se cuenta como lectura.
