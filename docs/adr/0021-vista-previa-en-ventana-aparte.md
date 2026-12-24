# 0021: Vista previa en una ventana aparte

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] seguir con la etapa 3; [Claude→MiguelRumbo] ventana aparte y no incrustada
- Afecta a: navegador 0.1.0, ajustes 0.6.0, app

## Contexto y problema

La persona quiere señalar algo en la página de su proyecto y pedir el cambio. Esa página puede traer código de cualquiera, así que no debe poder tocar Malacate.

## Decisión

1. **La página se abre en su propia ventana,** controlada desde la pestaña Navegador del panel.
2. **La página nunca llama a la app; la app le pregunta.** Malacate ejecuta en ella un guion que marca lo señalado y después lee la respuesta. No hay ningún camino en sentido contrario.
3. **Doble cierre:** Tauri rechaza lo que pide una página de fuera, y Malacate rechaza además todo lo que no venga de su ventana principal. Los avisos solo van a esa ventana.
4. **Solo páginas de este equipo:** `localhost`, `127.0.0.1`, `[::1]` y `algo.localhost`. Si la página quiere ir a otro lugar, se detiene y se dice. Tampoco abre ventanas ni descarga.
5. **Lo que contesta la página es dato, con topes.** La persona lo ve antes de escribir su nota, y a la IA le llega delimitado.
6. **Sus cookies y datos van aparte,** en `vista/`. No se toma nada del navegador personal.

## Qué se probó

En Linux, con una página hostil que intentó: seis llamadas a la app, escribirle directo al canal interno, abrir la pantalla de Malacate por dentro y en un marco, abrir otra ventana e irse a otro sitio, también con una redirección. Todo se rechazó. Señalar un botón no lo pulsó.

## Opciones consideradas

- **Dentro del panel, como otra vista web:** en Tauri sigue marcada como inestable y en Linux no respeta el lugar. Se puede retomar.
- **Un marco dentro de la pantalla:** no deja señalar, y pide abrir la política de seguridad de la ventana.
- **Un servidor intermedio que agregue el guion:** rompe la recarga en vivo de las herramientas de desarrollo.

## Consecuencias

- Son dos ventanas, no una como en el diseño.
- La nota lleva el elemento y su lugar, pero no una imagen: Tauri no la ofrece.
- Un marco incrustado de otro sitio, como un video o un cobro, no carga en la vista previa.
- La página puede leer los archivos públicos de la pantalla de Malacate. No contienen datos de la persona.
- Falta comprobar Windows y macOS.
