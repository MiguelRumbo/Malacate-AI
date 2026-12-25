# 0044: Conexiones a bases de datos con sqlx, y DynamoDB con la AWS CLI

- Estado: propuesto
- Fecha: 2026-12-25
- Decisores: [MiguelRumbo] conectarse a una base y ejecutar consultas, sí a `sqlx` y «Mejor con la AWS CLI» para DynamoDB; [Claude→MiguelRumbo] el resto
- Afecta a: bases 0.1.0 (nuevo), `Cargo.lock`

## Contexto y problema

Se quiere mirar y consultar una base sin salir de Malacate, y que una IA pueda ayudar sin romper nada. MiguelRumbo usa PostgreSQL, MySQL y DynamoDB.

## Decisión

1. **`sqlx` 0.9 para PostgreSQL, MySQL y MariaDB** (MIT o Apache-2.0), sin sus macros. Suma unas 36 librerías a `Cargo.lock`; el cifrado es `rustls`, que ya se usaba.
2. **`rusqlite` para SQLite.** Ya estaba.
3. **La AWS CLI para DynamoDB.** Usa la sesión de la persona: Malacate no ve ni guarda claves de AWS. Las consultas van en PartiQL, el SQL de AWS.
4. **Una conexión nace solo para leer.** El candado lo pone la base: una transacción `READ ONLY` y una sola orden, o abrir el archivo SQLite sin permiso de escribir. No se confía en leer el texto: `WITH … DELETE` parece lectura. En DynamoDB una orden solo puede ser una cosa, y pasa solo `SELECT`.
5. **Lo que cambia datos pide un sí con el texto exacto a la vista**, también a la persona.
6. **La contraseña vive en la memoria** hasta cerrar la conexión, apagar la extensión o cerrar la app. No va a ningún archivo. El [banco](0032-banco-de-credenciales.md) no se usa mientras nadie más revise su cifrado.
7. **Hay topes:** 500 filas, 5,000 letras por celda, límite de tiempo y botón para detener. En DynamoDB, 5 páginas por consulta, porque cada una se paga.
8. **Las bases de Malacate no se abren** desde aquí.

## Opciones consideradas

- **Un driver por cada base:** tres formas de hacer lo mismo.
- **ODBC:** pide instalar y configurar drivers en cada equipo.
- **El SDK de AWS:** decenas de librerías más, y manejar la sesión de AWS dentro de Malacate.
- **Decidir por la primera palabra si algo lee:** se comprobó que no basta.

## Consecuencias

- Hay que escribir la contraseña cada vez que se abre la app.
- Una base que solo acepta conexiones por un túnel SSH, o con un certificado propio como RDS comprobado, todavía no entra con «Cifrado y comprobado».
- `sqlx` va sin RSA, por un aviso de seguridad sin arreglo en esa librería: MySQL 8 no acepta la contraseña sin cifrar, y Malacate dice qué elegir.
- En «solo leer», una función de la propia base podría tener efectos fuera de la transacción. Con una base importante conviene además un usuario que solo pueda leer.
