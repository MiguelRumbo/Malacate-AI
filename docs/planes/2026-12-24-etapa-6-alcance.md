# Plan de la etapa 6: navegador, nube y escritorio

> **Para agentes:** esta etapa **no se construye con este plan**. El [diseño aprobado](../specs/2026-12-23-malacate-design.md) dice «se define al llegar». Aquí está lo que hay que averiguar primero y lo que ya se decidió.

**Meta:** que una IA use un navegador dentro de la app, ver las sesiones de nube de cada IA y, al final, manejar ventanas del escritorio.

**Diseño:** pantallas 08 y 13. [Capacidades de cada CLI](../investigacion/capacidades-cli.md).

**Estado:** 6A y 6B construidas y probadas con IAs simuladas ([ADR 0031](../adr/0031-una-ia-usa-el-navegador.md) y [ADR 0035](../adr/0035-mandar-a-la-nube-de-una-ia.md)); de 6C, solo alcance. Cada corte empieza con una investigación corta que termina en un ADR y en su plan detallado. Es la parte con más riesgo: aquí una IA actúa fuera del proyecto.

## Orden

| Corte | Requisito | Necesita antes |
|---|---|---|
| **6A. Una IA usa el navegador** | RF-70 | 3D |
| **6B. Sesiones de nube** | RF-71 | 3A, para traer cambios |
| **6C. Escritorio** | RF-72 | 6A, y que haya una forma segura en el sistema |

## 6A. Una IA usa el navegador

Ya dibujado: la persona ve lo que hace la IA y puede «Tomar el control», que la detiene.

Averiguar:
- [ ] ¿La vista de 3D se puede manejar en Linux y Windows, o hace falta un navegador aparte? Un navegador aparte es una dependencia grande: ADR.
- [ ] ¿Las tres IAs aceptan las mismas herramientas (`abrir`, `leer`, `clic`, `escribir`, `captura`) por el servidor de la etapa 2?

Ya decidido: perfil vacío, sin cookies de la persona; `localhost` sin preguntar y cualquier otro sitio pregunta; la página es dato; enviar formularios, comprar, publicar o escribir contraseñas siempre se detiene.

## 6B. Sesiones de nube

Averiguado en su documentación; falta verlo con las cuentas de MiguelRumbo:
- [x] Qué deja hacer cada CLI hoy: mandar, listar, leer el avance y traer. La pantalla 08 supone que cada una ofrece algo distinto.
- [x] Si usa el límite del plan o se cobra aparte.
- [x] Qué se sube exactamente, y cómo mostrarlo antes.

Lo que salió está en [sesiones de nube](../investigacion/2026-12-24-sesiones-de-nube.md).

Ya decidido: mandar un hilo a la nube **sube el código a esa empresa**, así que cada envío enseña qué sale y pide permiso; hay una lista por proyecto de qué IAs pueden recibirlo; un proyecto del trabajo nunca se envía.

## 6C. Escritorio

Límites conocidos: la CLI de Claude solo lo ofrece en macOS, y Wayland restringe que una app maneje otra.

Averiguar:
- [x] Si el portal de escritorio remoto de Wayland alcanza: da el ratón de toda la pantalla, no de una ventana. No se usa por ahora.
- [x] Qué ofrece Windows 11 para una sola ventana: se captura solo esa, pero el ratón es el mismo de la persona.
- [x] Si vale la pena: MiguelRumbo lo pidió para Blender y para probar ventanas (25 de diciembre).

**Hecho** según el [ADR 0039](../adr/0039-una-ia-usa-la-ventana-de-otra-app.md). Faltan las IAs reales y su PC.

Condición mínima: una ventana elegida por la persona, un botón para detener que siempre esté a la vista, y nunca pantallas de contraseñas, bancos o Ajustes del sistema.

## Lo que hace falta de MiguelRumbo

1. Haber usado las etapas 3 y 4.
2. Sus cuentas y su sí para las pruebas de 6B: gastan cuota y suben código.
3. Decir para qué quiere el control del escritorio, con un ejemplo real. De ahí sale si 6C se construye.

## Estado para retomar

- MiguelRumbo pidió 6A el 2026-12-24, con notas sobre los elementos y un banco de credenciales propio. El orden está en la [calificación](../calificacion.md#lo-que-sigue-en-orden).
- Pidió seguir «con todo lo pendiente» el mismo día: se hizo 6B, apagada de fábrica y sin mandar nada real.
- 6C: falta su ejemplo real. No empezar sin él.
