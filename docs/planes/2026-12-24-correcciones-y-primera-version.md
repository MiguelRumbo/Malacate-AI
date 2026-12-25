# Correcciones de la prueba real y primera versión

[MiguelRumbo] pidió corregir las cinco fallas importantes de la [prueba con Trip-Rank](../investigacion/2026-12-24-prueba-real-con-trip-rank.md), arreglar lo que vio en la pantalla, unir la rama y publicar para Windows y Linux.

| # | Tarea | Módulos | Cómo se comprueba |
|---|---|---|---|
| 1 | Reconocer lo que solo lee y permitir un programa en un hilo | permisos, hilos, app | `rf_20_solo_mirar_no_pregunta`, `rf_21_un_programa_se_permite_durante_un_hilo_y_los_frenos_siguen` |
| 2 | Juntar un hilo con el proyecto | git, hilos, app | `rf_40_juntar_lleva_todo_o_nada`, `rf_40_al_terminar_dice_que_falta_y_lo_lleva_al_proyecto` |
| 3 | Volver al chat del proyecto y decir a quién se escribe | app | `rf_31_el_proyecto_y_conversacion_llevan_al_chat_principal` |
| 4 | Avisar de lo que Codex no puede bajar y ofrecer las librerías | motores, hilos, app | `rf_31_dice_como_instalar_lo_que_le_falta_a_la_copia` |
| 5 | Resolver un pipeline desde «Te necesita» | app | `rf_60_lo_que_espera_sale_en_te_necesita…` |
| 6 | Carpeta y rama, ajuste de línea, Cambios, «Conectores y skills» | app | pruebas de `panel` e `integraciones`, y la ventana |
| 7 | Trip-Rank: ruta oculta al compartir y retraso solo al terminar, hecho con Malacate | ninguno | sus pruebas y su pull request |
| 8 | Unir la rama y publicar | CI | «Todo en verde» y los instaladores |
