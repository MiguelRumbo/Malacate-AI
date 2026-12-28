# 0037: Instaladores y publicación

- Estado: aceptado
- Fecha: 2026-12-24
- Decisores: [MiguelRumbo] publicar para Windows y Linux desde GitHub; [Claude→MiguelRumbo] cómo
- Afecta a: app, CI

## Contexto y problema

Hasta ahora la app se abría compilándola. Para probarla en Windows hace falta un instalador.

## Decisión

1. **Una etiqueta `v0.1.0` publica.** GitHub compila en Windows y en Linux y crea la versión con los dos instaladores y sus huellas SHA-256. La etiqueta debe ser igual a la versión de `Cargo.toml`.
2. **`.deb` para Linux e instalador NSIS para Windows**, solo para el usuario actual: no pide permisos de administrador.
3. **Se empaqueta con `@tauri-apps/cli`** 2.13.1, la herramienta oficial de Tauri (MIT o Apache-2.0), fijada en `package-lock.json`. Solo se usa al compilar.
4. **Un pull request que toca el empaquetado hace los instaladores y los reúne con sus huellas, sin publicarlos.** La etiqueta publica justo eso. Solo el paso que publica puede escribir en el repositorio.
5. **Las notas van en `docs/versiones/`**, en español y para quien usa la app.

## Consecuencias

- **Windows avisa que no conoce al autor**, porque el instalador no va firmado. Firmarlo cuesta dinero al año; lo decide MiguelRumbo.
- La app no se actualiza sola: hay que bajar cada versión. Cambió con el [ADR 0038](0038-malacate-se-actualiza.md).
- El repositorio era privado: para descargar había que entrar a GitHub con una cuenta con acceso. Desde el 2026-12-28 es público.
