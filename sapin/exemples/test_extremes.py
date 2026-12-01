#!/usr/bin/env python3
"""Test des extrêmes : toute la barre à pleine intensité (255) puis tout éteint,
en rouge, vert, bleu, puis blanc (le plus gourmand : ~3,6 A pour 60 LED).

    ~/exemple-project/.venv/bin/python ~/test_extremes.py [--leds 60] [--duree 3]
"""
import argparse
import signal
from time import sleep

from sapin import Guirlande


def arreter(signum, frame):
    raise KeyboardInterrupt


def main():
    signal.signal(signal.SIGTERM, arreter)
    p = argparse.ArgumentParser()
    p.add_argument("--leds", type=int, default=60)
    p.add_argument("--duree", type=float, default=3, help="secondes allumé et éteint")
    p.add_argument("--blanc-max", type=int, default=255,
                   help="intensité du blanc (limite le courant : 85 ≈ même courant qu'une couleur à 255)")
    a = p.parse_args()
    w = max(0, min(255, a.blanc_max))

    g = Guirlande(nombre_lumieres=a.leds)
    try:
        g.tout_eteindre()
        for nom, c in [("ROUGE 255", (255, 0, 0)), ("VERT 255", (0, 255, 0)),
                       ("BLEU 255", (0, 0, 255)), (f"BLANC {w}", (w, w, w))]:
            print(f"{nom} : tout ON", flush=True)
            g.tout_allumer(couleur=c)
            sleep(a.duree)
            print(f"{nom} : tout OFF", flush=True)
            g.tout_eteindre()
            sleep(a.duree)
        print("Test des extrêmes terminé.", flush=True)
    except KeyboardInterrupt:
        print("Interrompu.", flush=True)
    finally:
        g.tout_eteindre()


if __name__ == "__main__":
    main()
