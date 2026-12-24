# 0005: Usar las CLIs oficiales como motores

- Estado: aceptado por MiguelRumbo el 2026-12-23
- Fecha: 2026-12-23
- Decisores: [Claude→MiguelRumbo]
- Afecta a: motores, cuotas, permisos

## Contexto y problema

La app necesita que las IAs trabajen con archivos y comandos, usando la suscripción que cada persona ya paga.

## Opciones consideradas

1. Ejecutar los programas oficiales sin modificarlos, con la sesión de la persona.
2. Usar las APIs con clave y pago por uso.
3. Tomar la sesión de las CLIs y llamar directo a sus servidores.

## Decisión

La 1. La 2 cambia el costo y obliga a construir las herramientas de cada agente; puede agregarse después como otro motor. La 3 se descarta: implica manejar credenciales ajenas y va contra los términos de los proveedores.

## Consecuencias

### Positivas

- La app nunca toca credenciales.
- Cada IA conserva sus funciones: subagentes, skills y MCP.

### Negativas

- Dependemos de formatos que pueden cambiar.
- La persona debe instalar cada CLI e iniciar sesión.
- Los términos cambian y hay que revisarlos antes de distribuir la app.

## Enlaces

- [Módulo motores](../modulos/motores.md)
