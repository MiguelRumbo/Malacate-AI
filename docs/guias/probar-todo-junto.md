# Probar todo junto

La rama `prueba/todo-junto` tiene los pull requests 16 a 20: usar otras apps, consumo por skill y MCP, archivos de IA, extensiones y aislamiento. **`main` no cambia.** Con IAs simuladas no gasta mensajes, y los datos de prueba quedan aparte de los tuyos.

## Abrirla

Cierra Malacate. En la carpeta del proyecto:

**Linux**

```bash
sudo apt install bubblewrap xdg-dbus-proxy
git fetch && git switch prueba/todo-junto && git pull
npm --prefix app ci --ignore-scripts && npm --prefix app run build
MALACATE_DATOS="$HOME/malacate-junto" MALACATE_SIMULADO=1 cargo run -p malacate
```

**Windows, en PowerShell**

```powershell
git fetch; git switch prueba/todo-junto; git pull
npm --prefix app ci --ignore-scripts
npm --prefix app run build
$env:MALACATE_DATOS = "$HOME\malacate-junto"; $env:MALACATE_SIMULADO = "1"
cargo run -p malacate
```

La ventana debe llamarse «Malacate (simulado)». **No quites `MALACATE_DATOS`:** esta rama guarda los datos de una forma más nueva, y si la abres con los de siempre, la versión de `main` ya no podrá leerlos.

Agrega un proyecto **de prueba** que tenga Git y un `CLAUDE.md` con este renglón: ``- Nunca ejecutes `docker prune`.``

## Antes: que el bloqueo funcione en tu equipo

- **Ubuntu 24.04** pide estos tres comandos una sola vez. En la 26.04 no hacen falta.

  ```bash
  sudo apt install apparmor-profiles
  sudo cp /usr/share/apparmor/extra-profiles/bwrap-userns-restrict /etc/apparmor.d/
  sudo apparmor_parser -r /etc/apparmor.d/bwrap-userns-restrict
  ```

- **Windows 11** necesita la versión 24H2 o 25H2 con las actualizaciones de agosto de 2026 o posteriores. Se ponen en Windows Update.

Cierra Malacate y ábrelo otra vez.

## Qué probar, primero lo que más importa

1. **El bloqueo.** Con tu proyecto elegido, pulsa el escudo junto a su nombre y después **Comprobar ahora**. En Protegido, todo debe decir «Bloqueado» menos «Escribir en el proyecto». Es de verdad, también con IAs simuladas.
2. **Prestar un contenedor.** Con Docker abierto, crea uno de prueba:

   ```bash
   docker run -d --name prueba-malacate -e POSTGRES_PASSWORD=prueba -p 127.0.0.1:55432:5432 postgres:17-alpine
   ```

   Enciende Docker en **Extensiones**, abre `prueba-malacate` y elige «Leer y pedir cambios». En la conversación escribe `docker prueba-malacate registros`: contesta sin preguntar. Con `docker prueba-malacate reiniciar` te pregunta antes.
3. **Prestar una base.** Enciende Bases de datos. Nueva conexión: PostgreSQL, `localhost`, puerto `55432`, usuario `postgres`, «Sin cifrar», nombre `tienda`. La contraseña es `prueba`. Elige «Solo leer» y escribe `consulta tienda select 1`.
4. **Un archivo de IA que frena algo.** En **Equipo, Archivos de IA**, pulsa «Sí, interpretarlos» y enciende el bloqueo de `docker prune`. Escribe `docker prueba-malacate docker prune`: la pregunta debe decir que lo detiene tu freno. **Pulsa «No permitir».**
5. **Prestar una ventana.** En Extensiones enciende «Dejar que las IAs usen la ventana que les prestes». Abre un editor de texto vacío y escribe `ventana pulsa 100 100 escribe hola`. **El ratón y el teclado son de verdad.** Muévelo para tomar el control. En Linux solo funciona con X11: lo dice `echo $XDG_SESSION_TYPE`.
6. **Quién gastó.** Escribe `usa una skill` y mira **Consumo, Skills y MCP**.

Al terminar: `docker rm -f prueba-malacate`, borra la carpeta `malacate-junto` y vuelve con `git switch main`.

## Con una IA real

Las simuladas viven dentro de Malacate: a ellas el bloqueo no las toca. Para verlo con la tuya, abre la misma rama sin `MALACATE_SIMULADO` y con otra carpeta en `MALACATE_DATOS`. **Cada paso gasta un mensaje.**

1. Crea un archivo de mentira fuera del proyecto, como dice la [guía del aislamiento](aislamiento.md#comprobarlo-con-una-ia), y pídele que lo lea. Debe decir que no existe.
2. Préstale `prueba-malacate` y pídele: «dime qué contenedores te presté y lee sus registros».

En Solo mirar, Cerrado y Protegido, la IA no alcanza por su cuenta Docker, tus puertos ni tu pantalla. **Codex es la excepción:** en Windows, y en Ubuntu sin un ajuste, el bloqueo de Malacate solo le vale en Sin freno. En los demás modos, si no elegiste uno de aislamiento, usa el suyo; si lo elegiste, no abre ([por qué](aislamiento.md#codex-en-plan-preguntar-y-auto)). Lo que le prestas lo hace Malacate por ella, con los permisos de siempre.

## Qué se comprobó y qué no

| | Linux | Windows 11 |
|---|---|---|
| Abrir con datos de la versión de `main` | sí | no |
| Los once intentos de saltarse el bloqueo | sí | sí, en la máquina de GitHub |
| La IA encerrada usa Docker, una base y una ventana prestadas | sí, con una IA de mentira que hace de Claude | no |
| El freno de un archivo de IA detiene algo de Docker | sí | no |
| Ratón y teclado | sí, con X11 | sí, en la máquina de GitHub |
| La ventana de Malacate | sí, las pantallas nuevas | abre, en la máquina de GitHub; sin recorrer |
| Docker Desktop, una cuenta de AWS, Wayland, varias pantallas | no | no |
| Claude, Codex y Antigravity de verdad | no: gasta mensajes | no: gasta mensajes |

Más detalle de cada parte: [otras apps](usar-otras-apps.md), [archivos de IA](probar-archivos-de-ia.md), [extensiones](probar-las-extensiones.md), [aislamiento](aislamiento.md).
