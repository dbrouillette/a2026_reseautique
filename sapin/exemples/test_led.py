#!/usr/bin/env python3
"""Test de la barre LED WS2812B du Raspberry Pi « sapin » (bibliothèque sapin de Bastien Fortier, SPI0 MOSI).

Exécution sur le Pi (aucun sudo requis) :
    ~/exemple-project/.venv/bin/python ~/test_led.py --leds 60
"""
import argparse
from time import sleep

from sapin import Guirlande


def roue(pos, lum):
    """Couleur arc-en-ciel pour une position 0..255, mise à l'échelle par lum (0..255)."""
    pos %= 256
    if pos < 85:
        r, g, b = 255 - pos * 3, pos * 3, 0
    elif pos < 170:
        pos -= 85
        r, g, b = 0, 255 - pos * 3, pos * 3
    else:
        pos -= 170
        r, g, b = pos * 3, 0, 255 - pos * 3
    return (r * lum // 255, g * lum // 255, b * lum // 255)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--leds", type=int, default=60, help="nombre de LED de la barre")
    p.add_argument("--lum", type=int, default=40, help="luminosité max 0..255")
    a = p.parse_args()
    n, L = a.leds, a.lum

    g = Guirlande(nombre_lumieres=n)
    try:
        for nom, c in [("Rouge", (L, 0, 0)), ("Vert", (0, L, 0)),
                       ("Bleu", (0, 0, L)), ("Blanc", (L, L, L))]:
            print(nom, flush=True)
            g.tout_allumer(couleur=c)
            sleep(1)
        g.tout_eteindre()

        print("Une LED à la fois (vérifie la numérotation)", flush=True)
        for i in range(n):
            g.allumer(indice=i, couleur=(L, L // 2, 0))
            sleep(0.05)
            g.eteindre(indice=i)

        print("Chenillard (séquence)", flush=True)
        etapes = []
        for _ in range(2):
            for i in range(n):
                etapes += [(i, (0, L // 2, L), 60), (i, None, 0)]
        g.jouer_sequence(etapes=etapes)

        print("Arc-en-ciel", flush=True)
        for j in range(0, 256 * 2, 8):
            for i in range(n):
                g.allumer(indice=i, couleur=roue(i * 256 // n + j, L))
            sleep(0.02)
        print("Test terminé.", flush=True)
    finally:
        g.tout_eteindre()


if __name__ == "__main__":
    main()
