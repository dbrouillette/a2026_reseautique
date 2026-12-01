import time, random
from rpi_ws281x import Color

def remplir(c):
    for i in range(strip.numPixels()):
        strip.setPixelColor(i, c)
    strip.show()

# 1) on / off
def on():  remplir(Color(255, 255, 255))
def off(): remplir(Color(0, 0, 0))

# 2) couleur [nom] : couleur unie
COULEURS = {"rouge": (255,0,0), "vert": (0,255,0), "bleu": (0,0,255),
            "jaune": (255,255,0), "blanc": (255,255,255)}
def couleur(nom):
    r, g, b = COULEURS.get(nom, (255,255,255))
    remplir(Color(r, g, b))

# 3) noel : alterner rouge et vert
def noel(repetitions=10):
    for n in range(repetitions):
        for i in range(strip.numPixels()):
            c = Color(255,0,0) if (i + n) % 2 == 0 else Color(0,255,0)
            strip.setPixelColor(i, c)
        strip.show(); time.sleep(0.5)

# 4) arc : arc-en-ciel défilant
def roue(pos):
    if pos < 85:  return Color(pos*3, 255-pos*3, 0)
    if pos < 170: pos -= 85;  return Color(255-pos*3, 0, pos*3)
    pos -= 170;   return Color(0, pos*3, 255-pos*3)
def arc(cycles=3):
    for j in range(256*cycles):
        for i in range(strip.numPixels()):
            strip.setPixelColor(i, roue((i*256//strip.numPixels() + j) & 255))
        strip.show(); time.sleep(0.02)

# 5) neige : scintillement blanc
def neige(etapes=100):
    for _ in range(etapes):
        off()
        for _ in range(strip.numPixels() // 5):
            strip.setPixelColor(random.randrange(strip.numPixels()), Color(255,255,255))
        strip.show(); time.sleep(0.1)
