# 0058: Cerrar la ventana no detiene a las IAs

- Estado: aceptado
- Fecha: 2026-12-31
- Decisores: [MiguelRumbo] que con la X siga junto al reloj, y «Salir» para cerrarla; [Claude] cómo se arma
- Afecta a: app, ajustes 0.16.0

## Contexto y problema

Cerrar la ventana detenía los turnos, la agenda y la espera de cuota. Lo que distingue a Malacate es que el trabajo no se detenga, y T3 Code ya lo hace así.

## Opciones consideradas

1. **Esconder la ventana** y dejar un icono junto al reloj.
2. **Un servicio aparte** que trabaja sin la ventana. Permite reiniciar la ventana sola, pero son dos programas que instalar, actualizar y cerrar.
3. **Detener y retomar solo** al volver a abrir. Gasta un mensaje de más por hilo y no avanza mientras tanto.

## Decisión

La 1, encendida de fábrica y con interruptor en Ajustes › Hilos.

- **El icono** es una pieza de Tauri que ya estaba en `Cargo.lock`: se enciende `tray-icon`. Su menú dice qué pasa («2 trabajando, 1 te necesita»), abre la ventana y sale.
- **Salir** es el cierre de siempre: si una IA trabaja, pregunta.
- **Abrir Malacate otra vez** trae la que ya estaba. La segunda deja un archivo en la carpeta de datos, la primera lo borra y enseña su ventana, y la segunda se cierra. Antes decía «ya está abierta», y sin ventana a la vista eso no servía.
- **Si no hay quien dibuje iconos** (un Linux sin esa extensión), la X pregunta cuando hay algo en marcha y, si no lo hay, cierra.
- **La primera vez de cada sesión** un aviso del sistema dice dónde quedó. Sin él parece que se cerró.

## Consecuencias

- La memoria de la ventana sigue ocupada mientras Malacate está junto al reloj.
- En Ubuntu el instalador pide `libayatana-appindicator3-1`. Sin ella no hay icono y vale lo dicho arriba.
- Apagar o reiniciar la computadora sí detiene el trabajo, y suspenderla lo deja en pausa.
- Las ventanas de la vista previa no se esconden con la principal.
