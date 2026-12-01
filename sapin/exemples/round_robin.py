#!/usr/bin/env python3
"""Round robin : une LED allumée à la fois qui fait le tour de la barre.
La couleur change à chaque tour. Ctrl-C pour arrêter.

    ~/exemple-project/.venv/bin/python ~/round_robin.py [--leds 60] [--delai 0.05] [--duree 0]
"""
import argparse
import signal
import time

from sapin import Guirlande

COULEURS = [(60, 0, 0), (0, 60, 0), (0, 0, 60), (60, 40, 0), (40, 0, 60), (0, 50, 50)]


def arreter(signum, frame):
    raise KeyboardInterrupt


def main():
    # SIGTERM (pkill) et SIGINT (Ctrl-C, même en arrière-plan) éteignent proprement la barre.
    signal.signal(signal.SIGTERM, arreter)
    signal.signal(signal.SIGINT, arreter)
    p = argparse.ArgumentParser()
    p.add_argument("--leds", type=int, default=60)
    p.add_argument("--delai", type=float, default=0.05, help="secondes par LED")
    p.add_argument("--duree", type=float, default=0, help="secondes (0 = sans fin)")
    a = p.parse_args()

    g = Guirlande(nombre_lumieres=a.leds)
    fin = time.monotonic() + a.duree if a.duree > 0 else None
    tour = 0
    try:
        while fin is None or time.monotonic() < fin:
            couleur = COULEURS[tour % len(COULEURS)]
            for i in range(a.leds):
                g.allumer(indice=i, couleur=couleur)
                time.sleep(a.delai)
                g.eteindre(indice=i)
            tour += 1
    except KeyboardInterrupt:
        pass
    finally:
        g.tout_eteindre()
        print(f"Arrêt après {tour} tours.")


if __name__ == "__main__":
    main()
