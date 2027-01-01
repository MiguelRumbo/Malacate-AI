# Probar las extensiones: Docker y bases de datos

Con IAs simuladas y datos aparte: no gasta cuota ni toca tu Malacate de siempre. Usa solo bases de prueba.

## Abrir la rama

En una terminal, dentro de la carpeta del repositorio:

```bash
# Linux
git fetch origin && git switch feat/extensiones
npm --prefix app ci && npm --prefix app run build
MALACATE_DATOS="$HOME/malacate-extensiones" MALACATE_SIMULADO=1 cargo run -p malacate
```

```powershell
# Windows
git fetch origin; git switch feat/extensiones
npm --prefix app ci; npm --prefix app run build
$env:MALACATE_DATOS = "$HOME\malacate-extensiones"; $env:MALACATE_SIMULADO = "1"
cargo run -p malacate
```

## Una base de prueba

```bash
docker run -d --name prueba-malacate -e POSTGRES_PASSWORD=prueba -p 127.0.0.1:55432:5432 postgres:17-alpine
```

## Qué revisar

1. **Ajustes, Herramientas**: las dos vienen apagadas. Prende Docker y Bases de datos; aparecen en la barra.
2. **Docker:** abre `prueba-malacate`. Mira lo que escribe, ejecuta `ls /`, reinícialo.
3. **Quitar pregunta:** detenlo y pulsa «Quitar». Responde «Conservar» y enciéndelo.
4. **Bases de datos › Nueva conexión:** PostgreSQL, servidor `localhost`, puerto `55432`, usuario `postgres`. Al conectar, la contraseña es `prueba`.
5. Ejecuta `SELECT 1`. Luego `CREATE TABLE x (id int)`: no te deja, porque es solo para leer.
6. En «Cambiar» quita «Solo para leer», conecta y repite el `CREATE TABLE`: primero te enseña lo que va a hacer.
7. **DynamoDB:** elige tu perfil de la AWS CLI. Prueba solo con una tabla tuya de prueba: un `SELECT` sin la llave de partición lee la tabla y AWS lo cobra.
8. **Una IA:** en el contenedor elige «Leer y pedir cambios». En el chat de un proyecto escribe `docker prueba-malacate registros` y después `docker prueba-malacate reiniciar`: lo segundo te pide permiso.
9. **Apagar:** apaga las dos. Desaparecen de la barra y la IA ya no las puede usar.

Al terminar: `docker rm -f prueba-malacate` y borra la carpeta `malacate-extensiones`.
