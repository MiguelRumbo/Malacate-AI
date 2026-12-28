# Publicar una versión

Malacate se actualiza sola desde las versiones publicadas en GitHub. Cada versión va **firmada** con una llave tuya: la app solo instala lo que esa llave firmó.

La llave tiene dos partes:

| Parte | Archivo | Quién la puede ver |
|---|---|---|
| Privada | `malacate.key`, y su contraseña | Solo tú y GitHub. **Nunca la pegues en un chat ni le pidas a una IA que abra su carpeta** |
| Pública | `malacate.key.pub` | Cualquiera. Va dentro de la app |

## Una sola vez: crear la llave

> **Si pierdes la llave privada o su contraseña, las apps ya instaladas no podrán actualizarse nunca más.** Habría que instalar a mano otra vez.

Abre PowerShell y ejecuta los comandos en orden, uno por uno.

**1.** Entra a la carpeta de la app:

```powershell
Set-Location "$HOME\Videos\Malacate-AI\app"
```

**2.** Prepara la herramienta:

```powershell
npm.cmd ci --ignore-scripts
```

**3.** Crea la llave. Te pedirá una contraseña: **no la dejes vacía**. Al escribirla no se ve nada.

```powershell
.\node_modules\.bin\tauri.cmd signer generate -w "$HOME\.malacate-firma\malacate.key"
```

La llave queda en la carpeta `.malacate-firma` de tu usuario, fuera del proyecto.

**4.** Haz una copia fuera de esta computadora (una memoria USB o tu gestor de contraseñas) del archivo `malacate.key`, y guarda también la contraseña. Para abrir la carpeta:

```powershell
explorer.exe "$HOME\.malacate-firma"
```

**5.** Guarda la llave privada en GitHub. El comando la lee del archivo sin mostrarla:

```powershell
& "C:\Program Files\GitHub CLI\gh.exe" secret set TAURI_SIGNING_PRIVATE_KEY --repo MiguelRumbo/Malacate-AI --body (Get-Content -Raw "$HOME\.malacate-firma\malacate.key").Trim()
```

**6.** Guarda la contraseña en GitHub. Escríbela cuando la pida:

```powershell
& "C:\Program Files\GitHub CLI\gh.exe" secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD --repo MiguelRumbo/Malacate-AI
```

**7.** Muestra la llave **pública**:

```powershell
Get-Content "$HOME\.malacate-firma\malacate.key.pub"
```

Copia ese texto y pídele a la IA: «pon esta llave pública en `tauri.conf.json`». Entra por un pull request, como todo.

## En cada versión

1. **Pide a la IA** que suba el número de versión (en `Cargo.toml` y `Cargo.lock`) y que escriba las novedades en `docs/versiones/vX.md`, donde `X` es el número, por ejemplo `v0.1.2.md`. Si cambió alguna librería, que rehaga también la lista de licencias: `npm --prefix app ci --ignore-scripts` y `node .github/licencias.mjs`.
2. **Une el pull request** cuando esté en verde. Ese pull request ensaya la firma con una llave de usar y tirar.
3. **Pon la etiqueta**, que es lo que publica. Cambia `0.1.2` por tu número, en los dos últimos comandos.

```powershell
Set-Location "$HOME\Videos\Malacate-AI"
```

```powershell
git switch main
```

```powershell
git pull
```

```powershell
git tag v0.1.2
```

```powershell
git push origin v0.1.2
```

4. **Espera** a que termine «Release» en la pestaña *Actions* de GitHub. La versión aparece completa en *Releases* o no aparece: trae los dos instaladores, `SHA256SUMS.txt` y `latest.json`, que es lo que la app lee.

## Si falla

| Lo que dice | Qué hacer |
|---|---|
| Falta `docs/versiones/vX.md` | Escribir las novedades (paso 1) |
| Falta el secreto `TAURI_SIGNING_…` | Repetir el paso 5 o el 6 |
| `plugins.updater.pubkey` está vacía | Hacer el paso 7 |
| La llave privada no es pareja de `plugins.updater.pubkey` | La pública de la app y la privada de GitHub son de llaves distintas: repite los pasos 5 a 7 con la misma |
| No se pudo firmar | La contraseña guardada no es la de la llave: repite el paso 6 |

Cuando falla no se publica nada. Si el arreglo fue solo en los secretos, en *Actions* pulsa «Re-run failed jobs». Si hubo que cambiar el código, sube un número de versión y pon una etiqueta nueva.

**No cambies de llave** una vez que haya apps instaladas con ella: dejarían de actualizarse.
