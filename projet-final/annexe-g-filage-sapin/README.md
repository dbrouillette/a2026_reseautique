# Annexe G – Filage du sapin (montage validé avec la bibliothèque sapin)

Cette annexe décrit le montage qui a été testé et validé le 1er décembre 2026 : Raspberry Pi 4 (Ubuntu), 240 DEL WS2812B réparties en deux sections chaînées (180 + 60), pilotées par la bibliothèque `sapin`, développée par **Bastien Fortier**. Cette bibliothèque envoie les données par le bus SPI : le fil de données va donc sur la **broche physique 19 (GPIO10 – SPI0 MOSI)**, et aucun sudo n’est requis.

> [!CAUTION]
> **NE JAMAIS brancher les broches GPIO du Raspberry Pi avec des pinces crocodiles.** Elles glissent facilement et peuvent toucher deux broches voisines (par exemple le 5 V et une broche GPIO de 3,3 V) : cela augmente considérablement les chances de faire sauter le Raspberry Pi. Utilisez des fils Dupont femelles enfichés directement sur les broches.

### G.0 – Bibliothèque proposée et alternative NeoPixel

La bibliothèque `sapin` est **proposée** pour ce projet, mais elle n’est pas obligatoire. Les équipes peuvent aussi utiliser une bibliothèque NeoPixel, par exemple `rpi_ws281x` (Python, voir l’annexe E), `adafruit-circuitpython-neopixel` (Python) ou `rpi-ws281x` (Node.js, voir l’annexe E). Le choix de la bibliothèque change la broche de données à utiliser :

|  | **sapin (proposée)** | **NeoPixel (rpi\_ws281x / Adafruit)** |
|---|---|---|
| Auteur | Bastien Fortier | Projets libres (communauté / Adafruit) |
| Broche de données | 19 (GPIO10 – SPI0 MOSI) | 12 (GPIO18 – PWM), selon la configuration |
| Droits requis | Aucun sudo (accès à /dev/spidev0.0) | sudo (accès DMA / PWM) |
| Langages | Python (cœur en Rust) | Python et JavaScript (Node.js) |
| Mise à jour de la barre | Trame complète à chaque appel (≈ 8 ms pour 240 DEL) | On prépare toutes les DEL, puis un seul show() / render() |
| Documentation dans ce document | Annexe G | Annexe E |

**Important :** le branchement dépend de la bibliothèque choisie. Le reste de cette annexe (schéma, chaînage, alimentation, dépannage) s’applique aux deux; seule la broche de données change (19 pour sapin, 12 pour NeoPixel).

### G.1 – Schéma de branchement

![Schéma filage G](images/figure-4.png)

### G.2 – Broches GPIO utilisées sur le Raspberry Pi

| **Fonction** | **Broche physique** | **Nom GPIO** | **Raccord côté ruban** |
|---|---|---|---|
| Données | 19 | GPIO10 (SPI0 MOSI) | DIN de la 1re section, via un convertisseur de niveau 3,3 V → 5 V (recommandé par l’auteur) ou une résistance de 330 Ω |
| Masse | 6 (ou 9, 14, 20, 25, 30, 34, 39) | GND | GND du ruban ET GND de l’alimentation externe (masse commune) |
| 5 V (optionnel) | 2 ou 4 | 5V | +5V du ruban seulement pour un petit test (≈ 10 DEL max) |

**Attention :** avec la bibliothèque sapin, la broche 12 (GPIO18) ne fonctionne pas; elle sert seulement aux bibliothèques NeoPixel (annexe E). Repère : la broche 1 est dans le coin du connecteur, du côté du lecteur de carte microSD; les broches impaires sont sur la rangée intérieure.

### G.3 – Chaînage des sections de ruban

- Le signal circule dans un seul sens : repérez la flèche imprimée sur le ruban. Le Pi se branche sur l’entrée **DIN** de la première section.
- La sortie **DOUT** de la section 1 (180 DEL) se branche sur l’entrée **DIN** de la section 2 (60 DEL).
- Les DEL sont numérotées de 0 à 239 dans l’ordre du chaînage : 0 à 179 pour la section 1, 180 à 239 pour la section 2.
- Les GND de toutes les sections, de l’alimentation et du Raspberry Pi doivent être reliés ensemble.

### G.4 – Alimentation

Chaque DEL WS2812B consomme jusqu’à environ 20 mA par couleur (60 mA en blanc à pleine intensité). Estimations théoriques pour le montage complet :

| **Affichage (240 DEL)** | **Courant estimé** | **Remarque** |
|---|---|---|
| Une couleur pure à 255 (rouge, vert ou bleu) | ≈ 4,8 A | Testé et validé |
| Blanc à 85 | ≈ 4,8 A | Testé et validé (blanc limité volontairement) |
| Blanc à 255 | ≈ 14,4 A | Pire cas, non testé : exige une alimentation et un câblage dimensionnés |
| Animations normales (intensité ≤ 120) | ≈ 1 à 3 A | Usage typique (ex. vive\_le\_vent.py) |

- Utilisez une alimentation 5 V externe d’au moins 5 A pour le ruban; n’alimentez pas les 240 DEL par la broche 5 V du Pi.
- Réinjectez le +5 V et le GND au début de chaque section (et idéalement à la fin de la section de 180) pour éviter que les dernières DEL tirent vers le jaune ou l’orange.
- Utilisez des fils de calibre suffisant pour l’alimentation (18 AWG ou plus gros pour plusieurs ampères).

### G.5 – Configuration du Raspberry Pi

- Activer le SPI dans `/boot/firmware/config.txt` : `dtparam=spi=on` (puis redémarrer).
- L’utilisateur doit avoir accès à `/dev/spidev0.0` (groupes spi / dialout); aucun sudo n’est alors nécessaire.
- Limite de la bibliothèque : 433 DEL (trame de 192 octets fixes + 9 octets par DEL, dans un tampon SPI de 4096 octets).
- Sur un Pi 4, si les couleurs sont erratiques, fixer la fréquence du cœur : ajouter `core_freq_min=500` dans config.txt.
- Une seule application peut contrôler la guirlande à la fois; une deuxième instance échoue avec l’erreur 98.

### G.6 – Programme minimal (Python, bibliothèque sapin)
Fichier : [`exemple_sapin.py`](exemple_sapin.py)

```python
from time import sleep
from sapin import Guirlande

guirlande = Guirlande(nombre_lumieres=240)   # 180 + 60 DEL
try:
    guirlande.tout_allumer(couleur=(255, 0, 0))   # tout en rouge
    sleep(1)
    guirlande.allumer(indice=0, couleur=(0, 255, 0))
    guirlande.jouer_sequence(etapes=[(i, (0, 0, 120), 20) for i in range(240)])
finally:
    guirlande.tout_eteindre()
```

### G.7 – Dépannage (vérifier dans cet ordre)

- **Rien ne s’allume, mais le programme ne donne aucune erreur :** vérifiez l’alimentation 5 V du ruban. La bibliothèque envoie le signal sans retour : un ruban non alimenté ne génère aucune erreur.
- **Toujours rien :** le fil de données est-il sur la broche 19 (et non 12)? Est-il branché sur DIN (et non DOUT)?
- **Seule la première section s’allume :** vérifiez le lien DOUT → DIN entre les sections et la masse commune.
- **Couleurs fausses ou scintillement :** masse commune, résistance de 330 Ω, puis core\_freq\_min=500 sur le Pi 4.
- **Erreur 98 au démarrage :** une autre application contrôle déjà la guirlande; arrêtez-la d’abord.

---

[← Retour à l'énoncé du projet final](../README.md)
