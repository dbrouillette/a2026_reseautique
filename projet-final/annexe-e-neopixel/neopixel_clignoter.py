from rpi_ws281x import PixelStrip, Color
import time

NB_DEL   = 30     # nombre de DEL du ruban
BROCHE   = 18     # GPIO18 (broche physique 12), signal data
strip = PixelStrip(NB_DEL, BROCHE, 800000, 10, False, 128, 0)
strip.begin()

def tout(couleur):
    for i in range(strip.numPixels()):
        strip.setPixelColor(i, couleur)
    strip.show()

tout(Color(255, 0, 0))     # tout allumer en rouge
time.sleep(2)

# Clignoter en rouge chaque seconde (preuve de capture CTF)
while True:
    tout(Color(255, 0, 0)); time.sleep(0.5)
    tout(Color(0, 0, 0));   time.sleep(0.5)
