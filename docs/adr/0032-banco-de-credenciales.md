# 0032: Un banco de credenciales que la IA no ve

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] un banco propio «obviamente con máxima seguridad», con `argon2` y `chacha20poly1305`; [Claude→MiguelRumbo] cómo funciona
- Afecta a: credenciales 0.1.0 (nuevo), navegador, permisos, app

## Contexto y problema

En su propia página, una IA llega hasta donde piden entrar y ahí se detiene. MiguelRumbo quiere que Malacate escriba la clave, sin que la IA la conozca. Es distinto de los conectores ([ADR 0027](0027-conectores-que-abre-malacate.md)), donde no se guarda ninguna.

## Contra qué protege

| Amenaza | Control |
|---|---|
| Alguien copia el archivo, o un respaldo | Todo va cifrado, también los sitios y los usuarios. La llave sale de una contraseña maestra que no se guarda |
| Se prueban muchas contraseñas contra el archivo | `argon2id` con 64 MB por intento; mínimo 12 letras; sin pista ni recuperación |
| Se cambia algo del archivo | Todo va en un solo bloque atado a la versión del formato: si cambió un byte, no abre y no se escribe encima. Por fuera no se ve ni cuántas hay |
| La IA pide la clave, o la lee de la página | No hay herramienta que la devuelva. Malacate la escribe, la envía y vacía el campo, por si hay un «mostrar contraseña». Si la página la repite, también en la dirección, a la IA le llega tapada |
| Una página falsa imita a otra | Solo se ofrece la ficha del sitio **exacto**, con `https`. `ejemplo.com.malo.com` no recibe nada, y un subdominio tampoco. `http` solo vale para páginas de este equipo |
| El formulario la manda a otro sitio, o la pone en la dirección | Si se envía a otro sitio no se escribe. Nunca se envía con GET |
| La página cambia mientras se decide | El mismo guion que escribe comprueba antes el sitio, los campos y que sea de contraseña |
| Se usa sin que la persona lo sepa | Cada vez pregunta, también en Auto y en Sin freno, y dice en qué sitio y con qué usuario. No se puede recordar |
| Alguien se sienta con la app abierta | Se cierra solo a los 10 minutos sin uso y al cerrar la app |
| La clave queda en la memoria del programa | Se borra al terminar, y las demás ni se descifran. Queda una copia mientras su página sigue abierta, para poder taparla. Lo que copien por dentro la pieza web del sistema o la pantalla no se puede borrar |
| Aparece en la conversación, un registro o un error | Ningún tipo que la lleve se puede imprimir ni guardar; hay una prueba que la busca en la base y en los registros |

## Contra qué no protege

- **Un programa malicioso con la sesión de la persona abierta** puede leer la memoria de Malacate o lo que se teclea. Ningún banco local lo evita.
- **La propia página:** al escribir la clave, el sitio la recibe. Por eso importa que sea el exacto.
- **Una página de este equipo que escribió la propia IA:** puede quedarse con lo que reciba. La pantalla pide usar ahí solo contraseñas de prueba.
- **El usuario o correo:** la IA lo verá si la página lo muestra.
- **Un sitio que repita la clave disfrazada,** como letras separadas. Ese sitio ya la tenía.
- **Que alguien ponga una copia vieja del archivo:** abre con la maestra de entonces.
- **Olvidar la contraseña maestra:** lo guardado se pierde.

## Decisión

1. **Un archivo aparte de la base,** solo de la persona. Así un respaldo o una futura sincronización de la base no lo lleva.
2. **Cada una:** sitio, usuario, clave y una nota. La pantalla nunca la vuelve a enseñar.
3. **Cifrado:** `argon2id` convierte la contraseña maestra en una llave, y `XChaCha20-Poly1305` cifra todo con un número al azar nuevo cada vez que se guarda.
4. **Una herramienta más para la IA,** `navegador_entrar`: dice en qué sitio está, y la persona elige con qué ficha y aprueba. Permitir a secas no basta: sin elegir una, no se escribe nada. Si la página pide el usuario y la clave en dos pasos, se pregunta en cada uno.
5. **No para bancos, casas de bolsa ni criptomonedas.** Ahí la persona toma el control. Se reconocen por el nombre, así que la lista nunca es completa. Tampoco para registrarse ni cambiar una contraseña.
6. **Códigos de un solo uso y tarjetas:** fuera de esta versión.
7. **Apagado de fábrica.** No existe hasta que la persona crea su contraseña maestra.

## Opciones consideradas

- **El llavero del sistema:** cómodo, sin contraseña maestra; pero en Linux cualquier programa de la sesión lo lee una vez abierto, y es otra dependencia distinta por sistema. Se puede sumar después para no teclear la maestra cada vez.
- **Conectar 1Password o Bitwarden:** más probados que uno propio. Se pueden sumar como otra fuente de fichas; MiguelRumbo pidió uno propio.
- **Cifrar toda la base:** protege más datos, pero pide cambiar SQLite por otra versión. Es un riesgo abierto aparte.
