# Probar lo que ya trae cada IA

Rama `feat/lo-que-trae-cada-ia`. Lo que falta ver es lo que depende de tus cuentas y de Windows. Hasta el paso 5 no gasta mensajes.

## Abrirla

Cierra Malacate. En la carpeta del proyecto:

**Windows, en PowerShell:**

```powershell
git fetch; git switch feat/lo-que-trae-cada-ia; git pull
npm --prefix app ci --ignore-scripts
npm --prefix app run build
$env:MALACATE_DATOS = "$HOME\malacate-prueba-trae"
cargo run -p malacate
```

**Linux:**

```bash
git fetch && git switch feat/lo-que-trae-cada-ia && git pull
npm --prefix app ci --ignore-scripts && npm --prefix app run build
MALACATE_DATOS="$HOME/malacate-prueba-trae" cargo run -p malacate
```

**No quites `MALACATE_DATOS`**: la rama guarda los datos de una forma más nueva, y la versión instalada ya no podría leerlos.

## Recorrido

1. Agrega un proyecto personal y entra a **Conectores y skills**.
2. En **Lo que ya trae cada IA**, abre cada una. Compara con lo que tienes: en Claude, `/plugin` y `/agents` te lo enseñan.
3. En Claude, **Buscar en mi cuenta**. Deben salir los conectores que tienes en claude.ai. Repite en Codex con los de ChatGPT.
4. Enciende uno que solo lea, como tus notas. No enciendas uno del trabajo.
5. En **Archivos de IA**, elige **Solo lo que enciendas aquí** y enciende una regla.

Lo siguiente gasta unos cuatro mensajes:

6. A Claude: «Usa la skill X de mis plugins y dime en una línea qué te pidió». Con «Protegido».
7. A Codex, lo mismo.
8. A Claude: «Busca Y con mi conector Z». Malacate debe preguntar **antes**, con los datos a la vista.
9. A Claude: «¿Qué instrucciones de este proyecto tienes?». Debe decir solo la que encendiste.

## Si «Buscar en mi cuenta» no trae nada

Cierra y abre sesión en esa CLI, y busca otra vez. Si sigue igual, esto enseña qué contestó, sin gastar ni usar ningún conector:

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
