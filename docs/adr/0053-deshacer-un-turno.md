# 0053: Deshacer un turno regresa los archivos, no la conversación

- Estado: aceptado
- Fecha: 2026-12-29
- Decisores: [MiguelRumbo] que exista; [Claude] cómo se arma
- Afecta a: git 0.10.0, hilos 0.23.0

## Contexto y problema

Si lo que hizo una IA no sirve, la persona hoy le pide que lo quite (gasta cuota y puede quitar de más) o usa Git a mano. Malacate ya guarda cómo estaban los archivos antes de cada turno.

## Opciones consideradas

1. Regresar los archivos y borrar esos mensajes, como T3 Code. Cada IA guarda su propia sesión: habría que recortarla en cinco programas distintos, y no todos lo permiten.
2. Regresar solo los archivos, y avisarle a la IA.

## Decisión

La 2.

- **Uno por uno, desde el último que dejó cambios.** Después se puede seguir con el anterior, hasta diez.
- **Primero se enseña qué archivos regresan.** Se compara con cómo están ahora, así que incluye lo que la persona cambió después. No hay forma segura de separarlo.
- **Se puede rehacer.** Antes de tocar nada se guarda cómo está todo, y se anota. Vale hasta que alguien trabaje encima.
- **O regresa todo o no cambia nada:** si algo falla a la mitad, vuelve a como estaba.
- **No toca commits, ramas ni lo que Git ignora.** Si la IA hizo un commit, lo deshecho aparece como cambios sin guardar.
- **Un archivo de más de 5 MB se queda como está** y se dice: las marcas no los guardan, y quitarlo sería perderlo.
- **Con una IA o un ayudante trabajando ahí no se puede.** Si no se sabe cómo estaban los archivos antes de un turno, tampoco se ofrece deshacer uno anterior: se lo llevaría sin decirlo.
- **La siguiente IA recibe un aviso** antes del mensaje. Queda en la conversación y viaja en el relevo.

## Consecuencias

- Si después del aviso entra otra IA que ya había trabajado en ese hilo, no recibe el aviso aparte: solo verá los archivos. Se acepta.
- No regresa lo que un comando hizo fuera de la carpeta, como una base de datos.
