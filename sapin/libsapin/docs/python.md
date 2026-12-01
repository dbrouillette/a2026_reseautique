# Commander la guirlande en Python

## Branchement et installation

Sur Raspberry Pi OS, activez SPI avec `sudo raspi-config` dans les options
d’interface. Vérifiez que votre compte peut accéder à `/dev/spidev0.0`.

- Reliez MOSI de SPI0, GPIO10 (broche physique 19), à l’entrée **DIN** de la
  guirlande WS2812B à travers un convertisseur de niveau adapté de 3,3 V à 5 V.
- Alimentez la guirlande avec une alimentation 5 V dimensionnée pour le ruban.
  Reliez la masse de l’alimentation, du ruban et du Raspberry Pi.
- Indiquez le nombre réel de lumières. Une trame occupe 192 octets plus 9 octets
  par lumière. Le tampon SPI de 4 096 octets permet de piloter 433 lumières.
  Pour un ruban plus long, augmentez `spidev.bufsiz` et vérifiez les limites
  du contrôleur SPI.
- Si les couleurs scintillent, vérifiez la masse et la conversion de niveau,
  puis mesurez la fréquence SPI réelle à MOSI. Le pilote demande 2,4 MHz.
  Consultez la documentation WS281x pour les réglages d’horloge selon le Pi.
  [Documentation Raspberry Pi](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html)
  · [Documentation WS281x](https://github.com/jgarff/rpi_ws281x#spi)

Installez Rust 1.88 ou plus récent et Python 3.9 ou plus récent, puis installez
le module dans un environnement virtuel depuis le dossier du projet.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install .
```

## Interface

`Guirlande(nombre_lumieres)` ouvre SPI et éteint le ruban. Utilisez une seule
instance par ruban. Les indices commencent à zéro, côté **DIN**. Une couleur
est un triplet `(rouge, vert, bleu)` d’entiers compris entre 0 et 255.

| Méthode | Effet |
| --- | --- |
| `allumer(indice, couleur)` | Applique la couleur à une lumière. |
| `eteindre(indice)` | Éteint une lumière. |
| `tout_allumer(couleur)` | Applique la même couleur à toutes les lumières. |
| `tout_eteindre()` | Éteint toutes les lumières. |
| `jouer_sequence(etapes)` | Exécute une suite de triplets `(indice, couleur_ou_none, duree_ms)`. |

Dans une séquence, `None` éteint la lumière. Chaque étape applique la
modification, puis attend la durée indiquée en millisecondes. La durée peut
être nulle et va jusqu’à 4 294 967 295 ms. L’appel attend la fin de la dernière
étape et les lumières conservent leur dernier état. Une commande valide issue
d’un autre fil d’exécution peut interrompre la séquence. L’appel interrompu
lève alors `sapin.SequenceInterrompue`. Les valeurs hors limites provoquent
une `ValueError` et les erreurs d’accès au matériel une `OSError`.

## Essai sur le Raspberry Pi

Adaptez `nombre_lumieres` au ruban. Vérifiez que la première lumière
s’allume en rouge, que la deuxième clignote en vert pendant 200 ms, puis
que tout le ruban s’allume brièvement en bleu avant de s’éteindre.

```python
from time import sleep

from sapin import Guirlande

guirlande = Guirlande(nombre_lumieres=8)
try:
    guirlande.allumer(indice=0, couleur=(32, 0, 0))
    sleep(0.5)
    guirlande.eteindre(indice=0)
    guirlande.jouer_sequence(etapes=[(1, (0, 32, 0), 200), (1, None, 0)])
    guirlande.tout_allumer(couleur=(0, 0, 16))
    sleep(0.5)
finally:
    guirlande.tout_eteindre()
```
