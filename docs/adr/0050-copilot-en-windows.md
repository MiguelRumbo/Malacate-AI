# 0050: Copilot en Windows, sin encerrar y solo en Abierto

- Estado: aceptado
- Fecha: 2026-12-29
- Decisores: [MiguelRumbo] que solo se abra en proyectos en Abierto y que la app explique por qué; [Claude] cómo se arma
- Afecta a: aislamiento, motores, app. Los contratos no cambian. Cambia el [ADR 0046](0046-opencode-y-copilot.md) solo en Windows

## Contexto y problema

En Windows, `copilot login` guarda la sesión en el Administrador de credenciales, y desde el encierro no se alcanza. En Protegido, Malacate pedía iniciar sesión a quien ya lo había hecho. En Abierto sí trabaja: se probó con una cuenta real.

## Opciones consideradas

1. Abrirlo solo en Abierto, como a Antigravity ([ADR 0048](0048-antigravity-en-windows.md)).
2. Que Malacate lea la llave y se la pase. Contradice «Malacate no guarda llaves» y la deja a la vista de lo que Copilot ejecute.
3. Que Copilot guarde su sesión en un archivo de texto. Cualquier programa de la persona podría leerla.

## Decisión

La 1.

- Fuera de Abierto no se abre, no se ofrece, y el relevo y los hilos no lo eligen. La app dice por qué.
- Malacate no cambia el aislamiento por su cuenta.
- En Abierto, un aviso dice una vez por proyecto que trabaja sin encerrar.

En Linux no cambia nada.

## Consecuencias

### Positivas

- Ya no se pide una sesión que la persona ya inició.

### Negativas

- Sin bloqueo, lo que Copilot ejecute alcanza lo mismo que la persona. Lo frenan los permisos y el filtro.
- Quien entra con `COPILOT_GITHUB_TOKEN` o con un proveedor propio no usa esa sesión y podría trabajar encerrado. Tampoco se abre: una sola regla se entiende mejor. Si alguien lo pide, se revisa.
- GitHub ya no prueba a Copilot encerrado en Windows; sin encerrar, sí.
