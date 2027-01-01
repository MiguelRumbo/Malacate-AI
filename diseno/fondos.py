"""Convierte las fotos de los fondos en lo que usa la app.

Uso: python3 diseno/fondos.py CARPETA [DESTINO]

En CARPETA, una imagen por escena y hora, de cualquier tamaño: sierra-dia.png, sierra-amanecer.jpg, costa-noche.webp...
Escribe en DESTINO (app/src/ui/fondos) la grande, la miniatura y las dos ya desenfocadas que se ven a través del vidrio, y
enseña el renglón de cada escena para la tabla COMO de app/src/ui/fondos.ts. Pide Pillow y NumPy.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

ESCENAS = ("sierra", "tierra", "pradera", "ciudad", "costa")
HORAS = ("amanecer", "dia", "atardecer", "noche")
# La pantalla más ancha que se cuida es una 4K. No se agranda lo que llega más chico: no le daría detalle.
ANCHO = 3840
BASTA = 2560
CALIDAD = 90
NEGRO = np.array([5, 6, 12]) / 255
# Dónde cae el título en una ventana de 16:10, y qué tan clara puede quedar la imagen en el tema oscuro.
TITULO = np.s_[10:62, 70:200]
MEDIA = {"noche": 0.03}
MEDIA_DE_DIA = 0.055
TITULO_OSCURO = 0.14


def luz(a):
    lineal = np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)
    return lineal @ [0.2126, 0.7152, 0.0722]


def recortar(i):
    """Al centro, a 16:10."""
    ancho = min(i.width, round(i.height * 1.6))
    alto = round(ancho / 1.6)
    x, y = (i.width - ancho) // 2, (i.height - alto) // 2
    return i.crop((x, y, x + ancho, y + alto))


def arreglo(i, tamano):
    return np.asarray(i.resize(tamano, Image.LANCZOS)) / 255


def oscurecer(a, doble, velo):
    return (a * a if doble else a) * (1 - velo / 100) + NEGRO * velo / 100


def desenfocar(a):
    """48 px sobre una ventana de 1440; la orilla se repite para que no se oscurezca."""
    orilla = np.pad((a * 255).round().astype("uint8"), ((60, 60), (60, 60), (0, 0)), "edge")
    return Image.fromarray(orilla).filter(ImageFilter.GaussianBlur(20)).crop((60, 60, 780, 510)).resize((360, 225), Image.LANCZOS)


def uno(ruta, escena, hora, destino):
    i = recortar(Image.open(ruta).convert("RGB"))
    if i.width < BASTA:
        print(f"  ojo: {ruta.name} mide {i.width} de ancho; con menos de {BASTA} se ve borrosa en una pantalla grande")
    chica = arreglo(i, (288, 180))
    arriba = luz(chica)[TITULO]
    # Letras blancas si con tinta no se leerían.
    oscura = bool(np.median(arriba) < 0.18)
    if not oscura and np.percentile(arriba, 10) < 0.23:
        print(f"  ojo: en {ruta.name} el título cae sobre partes claras y oscuras; revisa que se lea")
    for velo in range(12, 64):
        queda = luz(oscurecer(chica, not oscura, velo))
        if queda.mean() <= MEDIA.get(hora, MEDIA_DE_DIA) and np.percentile(queda[TITULO], 95) <= TITULO_OSCURO:
            break
    base = destino / f"{escena}{HORAS.index(hora)}"
    grande = i if i.width <= ANCHO else i.resize((ANCHO, round(ANCHO / 1.6)), Image.LANCZOS)
    guardar = lambda imagen, resto, calidad: imagen.save(f"{base}{resto}.webp", quality=calidad, method=6)
    guardar(grande, "", CALIDAD)
    guardar(i.resize((544, 340), Image.LANCZOS), "-mini", CALIDAD)
    detras = arreglo(i, (720, 450))
    guardar(desenfocar(detras), "-vidrio", 88)
    guardar(desenfocar(oscurecer(detras, not oscura, velo)), "-vidrio-oscuro", 88)
    return f"[{str(oscura).lower()}, {str(not oscura).lower()}, {velo}]", Path(f"{base}.webp").stat().st_size


def main():
    carpeta = Path(sys.argv[1])
    destino = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(__file__).parent.parent / "app/src/ui/fondos"
    llegaron = {r.stem.lower(): r for r in carpeta.iterdir() if r.suffix.lower() in (".png", ".jpg", ".jpeg", ".webp")}
    peso = 0
    for escena in ESCENAS:
        renglon = []
        for hora in HORAS:
            ruta = llegaron.get(f"{escena}-{hora}")
            if ruta:
                como, pesa = uno(ruta, escena, hora, destino)
                peso += pesa
            renglon.append(como if ruta else "falta")
        if any(r != "falta" for r in renglon):
            print(f"  {escena.capitalize()}: [{', '.join(renglon)}],")
    print(f"{peso / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
