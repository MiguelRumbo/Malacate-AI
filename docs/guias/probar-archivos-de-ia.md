# Probar los archivos de IA

Rama `feat/archivos-de-ia`. Con IAs simuladas no gasta nada, y los datos de prueba quedan aparte de los tuyos.

## Abrirla

Cierra Malacate. En la carpeta del proyecto:

**Linux:**

```bash
git fetch && git switch feat/archivos-de-ia && git pull
npm --prefix app ci --ignore-scripts && npm --prefix app run build
MALACATE_DATOS="$HOME/malacate-prueba-archivos" MALACATE_SIMULADO=1 cargo run -p malacate
```

**Windows, en PowerShell.** Nadie la ha abierto ahí todavía.

```powershell
git fetch; git switch feat/archivos-de-ia; git pull
npm --prefix app ci --ignore-scripts
npm --prefix app run build
$env:MALACATE_DATOS = "$HOME\malacate-prueba-archivos"; $env:MALACATE_SIMULADO = "1"
cargo run -p malacate
```

La ventana debe llamarse «Malacate (simulado)». **No quites `MALACATE_DATOS`**: la rama guarda los datos de una forma más nueva, y si la abres con los de siempre, la versión de `main` ya no podrá leerlos.

## Recorrido

1. **Agrega un proyecto** que tenga `CLAUDE.md` o `AGENTS.md`. Se abre Equipo, «Archivos de IA», con la pregunta.
2. **Pulsa «No»** y después «Interpretarlos», para ver que puedes cambiar de opinión.
3. **Pulsa «Sí, interpretarlos».** La IA simulada solo separa los renglones que empiezan con `- `: «nunca» es un bloqueo, y «sin preguntar» con un comando entre comillas invertidas es un permiso. La de verdad entiende el texto.
4. **Enciende** una instrucción, un bloqueo con freno y un permiso. Mira el freno y el comando en la pestaña Ajustes del proyecto, Permisos.
5. **Conversa:** escribe «hola» con Claude y «abre AGENTS.md» con Codex. Vuelve a «Archivos de IA» y mira las cuentas.
6. **Cambia el archivo** en tu editor y vuelve: dice qué cambió y vuelve a preguntar.
7. **Comprueba que no los tocó:** `git status` en tu proyecto no debe enseñar nada nuevo, aparte de lo que cambiaste tú.

Con IAs reales, el paso 3 gasta un mensaje de la que elijas.
