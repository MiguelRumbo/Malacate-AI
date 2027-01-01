# Probar lo que ya trae cada IA

Lo que falta ver es lo que depende de tus cuentas y de Windows. Hasta el paso 5 no gasta mensajes.

## Abrirla

Cierra Malacate con **Salir**, en su icono junto al reloj. Para no tocar tus datos, abre la app de prueba con una carpeta aparte.

**Windows, en PowerShell**, desde la carpeta donde está el programa:

```powershell
$env:MALACATE_DATOS = "$HOME\malacate-prueba-cuenta"
.\malacate.exe
```

**Linux:**

```bash
MALACATE_DATOS="$HOME/malacate-prueba-cuenta" ./malacate
```

## Recorrido

1. En **Tus IAs**, al pulsar cada una, están los comandos. Comprueba tus sesiones en una terminal: `claude auth status` y `codex login status`.
2. Agrega un proyecto personal solo con Claude y entra a sus ajustes, **Conectores y skills**. Sin pulsar nada deben salir Claude, Codex y las demás que tengas.
3. En unos segundos, la fila de Claude debe decir cuántos conectores y skills hay **en tu cuenta**. Compáralos con los de claude.ai. Igual con Codex y los conectores y complementos de ChatGPT. Las skills que creaste tú en ChatGPT no salen: Codex no las lista. En Antigravity deben salir los complementos que instalaste en su app.
4. Abre la fila y enciende un conector que solo lea, como tus notas. No enciendas uno del trabajo.
5. En **Contexto**, «Más», elige **Solo lo que enciendas aquí** y enciende una regla.

Lo siguiente gasta unos cuatro mensajes:

6. A Claude: «Usa la skill X de mis plugins y dime en una línea qué te pidió». Con «Protegido».
7. A Codex, lo mismo.
8. A Claude: «Busca Y con mi conector Z». Malacate debe preguntar **antes**, con los datos a la vista.
9. A Claude: «¿Qué instrucciones de este proyecto tienes?». Debe decir solo la que encendiste.

## Si no sale nada de tu cuenta

Cierra y abre sesión en esa CLI, y pulsa **Volver a revisar**. Si sigue igual, esto enseña qué contestó, sin gastar ni usar ningún conector:

```bash
cargo test -p motores -- --ignored --nocapture consulta_los_conectores_de_la_cuenta
```

Lista los nombres de tus conectores: míralo antes de compartirlo.

## Qué ya se probó

En Linux, con las CLIs de verdad y un modelo de mentira, y el stack [dev-stack](https://github.com/MiguelRumbo/dev-stack) instalado:

| | Skills | Agentes | ¿Usó una? |
|---|---|---|---|
| Claude | 53, las carga | 22, los carga | sí |
| Codex | 54: 53 se las da Malacate si está encerrada | 21, los carga | sí |
| Copilot | 28: 27 se las da Malacate si está encerrada | 1 suyo sí, 21 de plugins no | sí |
| OpenCode | 3: 2 se las da Malacate si está encerrada | 1, no le llega | no se intentó con una de dev-stack |

En GitHub, el workflow «IAs» lo repite con un plugin de prueba en Linux y en Windows.
