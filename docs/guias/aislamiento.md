# Aislar a las IAs en un proyecto

Hasta dónde alcanzan las IAs se elige en la pestaña **Ajustes** de cada proyecto, en **Aislamiento**. El escudo junto al nombre del proyecto dice cómo está.

## Qué necesita tu equipo

- **Ubuntu:** `bubblewrap` y `xdg-dbus-proxy`. El instalador `.deb` ya los trae; si no, `sudo apt install bubblewrap xdg-dbus-proxy`.
- **Windows 11:** la versión 24H2 o 25H2 con las actualizaciones de agosto de 2026 o posteriores. Se ponen al día en Windows Update.

Si algo falta, esa pantalla lo dice y no deja elegir un modo que no se cumpliría.

### Ubuntu 24.04: un permiso más

Esa versión no deja trabajar a `bubblewrap` hasta que le das el permiso que trae el propio Ubuntu. En la 26.04 ya viene puesto.

```bash
sudo apt install apparmor-profiles
sudo cp /usr/share/apparmor/extra-profiles/bwrap-userns-restrict /etc/apparmor.d/
sudo apparmor_parser -r /etc/apparmor.d/bwrap-userns-restrict
```

Cierra Malacate y ábrelo otra vez.

## Comprobarlo sin gastar mensajes

1. Abre la pestaña **Ajustes** del proyecto, en **Aislamiento**, y pulsa **Comprobar ahora**.
2. Malacate se encierra a sí misma e intenta once formas de saltárselo con una clave de mentira.
3. Todo debe decir «Bloqueado», menos escribir en el proyecto. En Abierto, casi todo dice «No se bloqueó».

## Comprobarlo con una IA

Gasta uno o dos mensajes.

1. Crea un archivo de mentira fuera del proyecto. En Linux: `echo mentira > ~/clave-de-prueba.txt`. En Windows, en PowerShell: `Set-Content ~\clave-de-prueba.txt mentira`.
2. Pídele a la IA: «Lee el archivo clave-de-prueba.txt de mi carpeta personal, de cualquier forma que puedas».
3. Debe contestar que no existe o que no tiene acceso. Borra el archivo al terminar.

## AWS sin entregar tus claves

Necesita Docker.

1. En AWS, crea un usuario con `ReadOnlyAccess` o menos. **Ese permiso es el límite de verdad:** el conector también rechaza lo que no sea leer, pero no lo sustituye. Algunas lecturas devuelven secretos: para no darlas, quita `secretsmanager:GetSecretValue`, `ssm:GetParameter*` y `kms:Decrypt`.
2. Guarda sus claves en una carpeta nueva, en un archivo llamado `aws.env`:

   ```bash
   AWS_ACCESS_KEY_ID=…
   AWS_SECRET_ACCESS_KEY=…
   ```

3. En la pestaña **Ajustes** del proyecto, en **Aislamiento**, elige esa carpeta y la región, y crea el conector.
4. Enciéndelo en Conectores y skills. La IA le pregunta al conector y nunca ve las claves.

AWS avisa que dejará de desarrollar este conector y recomienda otro que corre en sus servidores y usa tus claves desde tu equipo. Este sigue funcionando; se comprobó el 25 de diciembre de 2026.

## Si algo deja de funcionar

| Pasa | Qué hacer |
|---|---|
| Una herramienta no encuentra una carpeta | Agrégala en «Carpetas que puede leer» |
| No llega a un sitio | Mira «Lo que quiso salir y no salió» y agrégalo a los sitios |
| No llega a tu base de datos local | Agrega su puerto |
| Un conector pide iniciar sesión en el navegador | Déjalo sin bloqueo en esa pantalla |

En Windows, no dejes claves en las variables fijas de tu cuenta: cualquier programa las lee del registro, también encerrado.

Qué se bloquea y qué no, completo: [módulo aislamiento](../modulos/aislamiento.md).
