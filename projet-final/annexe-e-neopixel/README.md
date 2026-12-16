# Annexe E – Alternative NeoPixel (rpi\_ws281x) : branchement et programme

Cette annexe présente l’alternative NeoPixel à la bibliothèque sapin proposée. Avec une bibliothèque NeoPixel (rpi\_ws281x), le signal de données part de la **broche GPIO18 (broche physique 12)** vers l’entrée DIN du ruban. Si vous utilisez la bibliothèque sapin, suivez plutôt l’annexe G : **le fil de données va alors sur la broche 19.**

> [!CAUTION]
> **NE JAMAIS brancher les broches GPIO du Raspberry Pi avec des pinces crocodiles.** Elles glissent facilement et peuvent toucher deux broches voisines (par exemple le 5 V et une broche GPIO de 3,3 V) : cela augmente considérablement les chances de faire sauter le Raspberry Pi. Utilisez des fils Dupont femelles enfichés directement sur les broches.

### E.1 – Schéma de branchement

![Picture 1428401309](images/figure-3.png)

Branchez la masse (GND) du Raspberry Pi, du ruban et de l’alimentation 5 V ensemble (masse commune). Pour plus d’une dizaine de DEL, utilisez une alimentation 5 V externe pour le ruban (ne tirez pas tout le courant du Pi). Ajoutez une résistance d’environ 330 Ω sur la ligne de données.

### E.2 – Programme en Python (rpi\_ws281x)
Installation : sudo pip3 install rpi\_ws281x — à lancer avec sudo (accès GPIO/DMA).

Fichier : [`neopixel_clignoter.py`](neopixel_clignoter.py)

```python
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
```

### E.3 – Programme en JavaScript (Node.js, rpi-ws281x)
Installation : npm install rpi-ws281x — à lancer avec sudo.

Fichier : [`neopixel_clignoter.js`](neopixel_clignoter.js)

```javascript
const ws281x = require('rpi-ws281x');

const NB_DEL = 30;
ws281x.configure({ leds: NB_DEL, gpio: 18, brightness: 128 });
const pixels = new Uint32Array(NB_DEL);

pixels.fill(0xff0000);        // tout allumer en rouge (0xRRGGBB)
ws281x.render(pixels);

// Clignoter en rouge chaque seconde (preuve de capture CTF)
let allume = true;
setInterval(() => {
  pixels.fill(allume ? 0xff0000 : 0x000000);
  ws281x.render(pixels);
  allume = !allume;
}, 500);
```

### E.4 – Les 5 animations de la couche application (Python)
Chaque fonction correspond à une commande de la couche application : on/off, couleur \[nom\], noel, arc et neige. Réutilise la configuration PixelStrip de la section E.2.

Fichier : [`animations.py`](animations.py)

```python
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
```

### E.5 – Les 5 animations de la couche application (JavaScript)
Réutilise la configuration ws281x de la section E.3.

Fichier : [`animations.js`](animations.js)

```javascript
const montrer = () => ws281x.render(pixels);
const remplir = (c) => { pixels.fill(c); montrer(); };
const rgb = (r, g, b) => (r << 16) | (g << 8) | b;

// 1) on / off
const on  = () => remplir(rgb(255,255,255));
const off = () => remplir(rgb(0,0,0));

// 2) couleur [nom] : couleur unie
const COULEURS = { rouge:rgb(255,0,0), vert:rgb(0,255,0), bleu:rgb(0,0,255),
                   jaune:rgb(255,255,0), blanc:rgb(255,255,255) };
const couleur = (nom) => remplir(COULEURS[nom] ?? rgb(255,255,255));

// 3) noel : alterner rouge et vert
function noel(repetitions = 10) {
  let n = 0;
  const id = setInterval(() => {
    for (let i = 0; i < NB_DEL; i++)
      pixels[i] = ((i + n) % 2 === 0) ? rgb(255,0,0) : rgb(0,255,0);
    montrer();
    if (++n >= repetitions) clearInterval(id);
  }, 500);
}

// 4) arc : arc-en-ciel défilant
function roue(pos) {
  if (pos < 85)  return rgb(pos*3, 255-pos*3, 0);
  if (pos < 170) { pos -= 85; return rgb(255-pos*3, 0, pos*3); }
  pos -= 170;    return rgb(0, pos*3, 255-pos*3);
}
function arc(cycles = 3) {
  let j = 0;
  const id = setInterval(() => {
    for (let i = 0; i < NB_DEL; i++)
      pixels[i] = roue((Math.floor(i*256/NB_DEL) + j) & 255);
    montrer();
    if (++j >= 256*cycles) clearInterval(id);
  }, 20);
}

// 5) neige : scintillement blanc
function neige() {
  setInterval(() => {
    pixels.fill(0);
    for (let k = 0; k < NB_DEL/5; k++)
      pixels[Math.floor(Math.random()*NB_DEL)] = rgb(255,255,255);
    montrer();
  }, 100);
}
```

---

[← Retour à l'énoncé du projet final](../README.md)
