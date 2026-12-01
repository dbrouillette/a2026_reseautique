#!/usr/bin/env python3
"""Spectacle de lumières sur le refrain de « Vive le vent » (mélodie de Jingle Bells, domaine public).

Chaque note = un « punch » de couleur sur toute la barre, puis des étincelles aléatoires.
Les notes longues déclenchent un balayage rouge/vert d'un bout à l'autre de la barre.
Décompte de 3 flashs blancs au début pour se synchroniser avec la musique.

    ~/exemple-project/.venv/bin/python ~/vive_le_vent.py [--leds 240] [--bpm 120] [--tours 2] [--lum 120]
"""
import argparse
import random
import signal
import time

from sapin import Guirlande

# Refrain : (note, durée en temps). Une noire = 1 temps.
A = [("E", 1), ("E", 1), ("E", 2),
     ("E", 1), ("E", 1), ("E", 2),
     ("E", 1), ("G", 1), ("C", 1.5), ("D", 0.5),
     ("E", 4)]
REFRAIN = (
    A
    + [("F", 1), ("F", 1), ("F", 1.5), ("F", 0.5),
       ("F", 1), ("E", 1), ("E", 1), ("E", 0.5), ("E", 0.5),
       ("E", 1), ("D", 1), ("D", 1), ("E", 1),
       ("D", 2), ("G", 2)]
    + A
    + [("F", 1), ("F", 1), ("F", 1), ("F", 1),
       ("F", 1), ("E", 1), ("E", 1), ("E", 0.5), ("E", 0.5),
       ("G", 1), ("G", 1), ("F", 1), ("D", 1),
       ("C", 4)]
)

# Une couleur par note (palette de Noël funky)
TEINTE = {
    "C": (255, 0, 0),      # rouge
    "D": (255, 90, 0),     # orange
    "E": (0, 255, 30),     # vert
    "F": (0, 160, 255),    # bleu glacier
    "G": (255, 0, 160),    # rose
}
OR = (255, 170, 20)
BLANC = (255, 255, 255)


def echelle(c, f):
    return tuple(max(0, min(255, int(v * f))) for v in c)


def arreter(signum, frame):
    raise KeyboardInterrupt


class Spectacle:
    def __init__(self, g, n, lum, rng):
        self.g, self.n, self.rng = g, n, rng
        self.f = lum / 255
        self.sens = True

    def attendre(self, t):
        reste = t - time.perf_counter()
        if reste > 0:
            time.sleep(reste)

    def note(self, nom, debut, fin, longue):
        g, n, f = self.g, self.n, self.f
        base = TEINTE[nom]
        # Punch : toute la barre éclatante, puis fond tamisé
        g.tout_allumer(couleur=echelle(base, f))
        self.attendre(debut + 0.05)
        g.tout_allumer(couleur=echelle(base, f * 0.12))
        if longue:
            # Balayage rouge/vert façon sucre d'orge, sens alterné
            ordre = range(n) if self.sens else range(n - 1, -1, -1)
            self.sens = not self.sens
            for k, i in enumerate(ordre):
                if time.perf_counter() > fin - 0.015:
                    break
                c = (255, 0, 0) if (i // 8) % 2 == 0 else (0, 255, 0)
                g.allumer(indice=i, couleur=echelle(c, f))
        else:
            # Étincelles : or, blanc ou la couleur de la note
            while time.perf_counter() < fin - 0.015:
                c = self.rng.choice((OR, BLANC, base))
                g.allumer(indice=self.rng.randrange(n), couleur=echelle(c, f))
        self.attendre(fin)

    def decompte(self, t0, temps):
        for k in range(3):
            self.g.tout_allumer(couleur=echelle(BLANC, self.f * 0.6))
            self.attendre(t0 + k * temps + 0.08)
            self.g.tout_eteindre()
            self.attendre(t0 + (k + 1) * temps)
        self.attendre(t0 + 4 * temps)

    def finale(self, t0):
        g = self.g
        for k in range(25):
            g.tout_allumer(couleur=echelle(OR, self.f * (1 - k / 25)))
            self.attendre(t0 + (k + 1) * 0.06)
        g.tout_eteindre()


def main():
    signal.signal(signal.SIGTERM, arreter)
    p = argparse.ArgumentParser()
    p.add_argument("--leds", type=int, default=240)
    p.add_argument("--bpm", type=float, default=120, help="tempo (noires par minute)")
    p.add_argument("--tours", type=int, default=2, help="nombre de refrains")
    p.add_argument("--lum", type=int, default=120, help="intensité max 0..255")
    a = p.parse_args()

    temps = 60 / a.bpm
    g = Guirlande(nombre_lumieres=a.leds)
    s = Spectacle(g, a.leds, max(0, min(255, a.lum)), random.Random())
    try:
        g.tout_eteindre()
        print(f"Décompte… ({a.bpm:g} bpm)", flush=True)
        t = time.perf_counter()
        s.decompte(t, temps)
        t += 4 * temps
        for tour in range(a.tours):
            print(f"Refrain {tour + 1}/{a.tours}", flush=True)
            for nom, duree in REFRAIN:
                fin = t + duree * temps
                s.note(nom, t, fin, longue=duree >= 4)
                t = fin
        s.finale(time.perf_counter())
        print("Joyeux Noël !", flush=True)
    except KeyboardInterrupt:
        print("Interrompu.", flush=True)
    finally:
        g.tout_eteindre()


if __name__ == "__main__":
    main()
