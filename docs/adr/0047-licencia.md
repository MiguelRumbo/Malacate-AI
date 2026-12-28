# 0047: Gratis y con el código a la vista, pero solo el autor puede venderla

- Estado: aceptado
- Fecha: 2026-12-28
- Decisores: [MiguelRumbo] gratis, que se pueda modificar, que nadie más la monetice y que las empresas también la usen gratis; [Claude→MiguelRumbo] cuál licencia
- Afecta a: README, instaladores, colaboraciones

> Esto es información para decidir, no asesoría legal.

## Contexto y problema

MiguelRumbo pidió que Malacate sea abierta y gratis, conservar el derecho de monetizarla, y que los demás no puedan hacerlo aunque la modifiquen. Hasta hoy no tenía licencia: todos los derechos reservados. Las versiones 0.1.0 y 0.2.0 salieron así, en un repositorio privado que MiguelRumbo hizo público el 2026-12-28.

Una licencia «open source» no puede cumplirlo: la [definición de la OSI](https://opensource.org/osd) prohíbe restringir campos de uso (punto 6) y vender (punto 1). Lo que se busca se llama **código disponible** (*source-available*), y así hay que anunciarlo.

## Opciones consideradas

Leídas en su texto. En todas, MiguelRumbo puede vender y cambiar la licencia de versiones nuevas mientras los derechos sean solo suyos. Lo ya publicado conserva la que tenía.

| Licencia | ¿Una empresa la usa gratis en su trabajo? | ¿Otro puede vender una copia modificada? | Lo que pesa |
|---|---|---|---|
| **Sustainable Use 1.0** | Sí, para su propio uso interno | No, nunca | Las empresas no necesitan comprar una licencia para usarla por dentro |
| **PolyForm Noncommercial 1.0.0** | No; escuelas, gobierno y organizaciones sin fines de lucro, sí | No, nunca | Un independiente tampoco puede usarla para trabajar |
| PolyForm Shield 1.0.0 | Sí | No si compite; sí dentro de algo que no compita | También prohíbe una versión modificada **gratis** que compita |
| FSL 1.1 | Sí | No durante dos años | Cada versión pasa a Apache 2.0 a los dos años, y entonces cualquiera la vende |
| BUSL 1.1 | Solo si se agrega un permiso | No hasta la fecha de cambio | A los cuatro años, como mucho, pasa a una licencia abierta |
| AGPL 3.0 con licencia comercial | Sí | **Sí**, si entrega su código | Es la única abierta de verdad, pero no cumple lo pedido |

## Decisión

**Sustainable Use License 1.0**, sin cambios en su texto (`SUL-1.0` en SPDX). Es la menos restrictiva que cumple todo lo pedido y sin fecha de caducidad. La escribió n8n a partir de la Elastic License 2.0 e [invita a otros proyectos a usarla](https://blog.n8n.io/announcing-new-sustainable-use-license).

MiguelRumbo eligió el 2026-12-28 que independientes y empresas también la usen gratis para trabajar. Eso descarta PolyForm Noncommercial.

Además:

1. **Los instaladores llevan la licencia y las de terceros.** `LICENCIAS-DE-TERCEROS.txt` lo escribe `.github/licencias.mjs`, que falla si una librería nueva trae una licencia sin revisar.
2. **No se une código de otras personas** hasta tener un acuerdo firmado ([CONTRIBUTING](../../CONTRIBUTING.md)).
3. **El nombre y el logotipo quedan fuera.** La licencia no los protege por sí sola: eso es un registro de marca.

## Terceros

Se revisaron las 495 librerías que viajan en los instaladores de Linux y Windows, más el cargador de WebView2. Ninguna impide reservar la venta.

- Casi todas son MIT, Apache 2.0, BSD, ISC o parecidas: solo piden conservar sus avisos. Hasta la 0.2.0 los instaladores no los traían.
- Cuatro son MPL 2.0 (`cssparser`, `selectors`, `dtoa-short`, `option-ext`). Obliga solo con esos archivos, que se usan sin cambios; basta decir dónde está su código.
- Las dos tipografías son OFL 1.1: pueden ir dentro de la app, no venderse solas.
- Git, `bubblewrap`, `xdg-dbus-proxy` y WebKitGTK se instalan aparte, con sus propias licencias.
- De otras apps investigadas no se encontró código dentro del repositorio, solo notas sobre ellas. Se buscó por nombre y por avisos de autoría; no es una comparación línea por línea.

## Consecuencias

### Positivas

- Cualquiera puede usarla, leerla y cambiarla sin pagar.
- Queda abierto vender funciones extra, soporte, un servicio o licencias para usos que esta no permite.

### Negativas

- No se puede llamar «open source», y algunos programadores y tiendas de paquetes no aceptan estas licencias.
- «Uso interno de negocio» deja casos en duda, por ejemplo cobrar por instalarla o dar soporte.
- Pasar después a una licencia más estricta solo sirve para las versiones nuevas.
- La licencia se apoya en el derecho de autor, y buena parte del código la escribió una IA. Ver abajo.

## Lo que conviene llevar a un abogado

1. **Cuánto protege el derecho de autor un código escrito con IA.** En México, la Suprema Corte confirmó que no se registra una obra atribuida a una IA ([amparo directo 6/2025](https://www2.scjn.gob.mx/juridica/engroses/2/2025/1/2_346361_7265_firmado.pdf)), sin fijar cuánto aporte humano basta. En Estados Unidos, [solo dar instrucciones no alcanza](https://www.copyright.gov/newsnet/2025/1060.html), pero sí lo que una persona elige, ordena o modifica. Ayuda conservar la bitácora, los diseños y las decisiones propias.
2. **El contrato de trabajo de MiguelRumbo.** Lo que un empleado programa en sus funciones o por instrucciones de su empleador es de este, salvo pacto en contrario ([artículo 103](https://mley.mx/LFDA/articulo/103/)).
3. **El acuerdo para colaboradores,** por escrito como pide la ley.
4. **La marca,** antes de anunciar la app.

## Antes de vender

Revisar los términos de cada IA que Malacate abre. [Anthropic](https://code.claude.com/docs/en/legal-and-compliance.md) pide aceptar sus términos comerciales a los productos que corren Claude Code, no modificarlo y que cada persona entre con su cuenta. Los de OpenAI, Google, GitHub y OpenCode no se han revisado.

## Enlaces

- [Bitácora](../BITACORA.md), 2026-12-28
- [Publicar una versión](../guias/publicar-una-version.md)
