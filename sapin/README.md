# sapin – piloter un ruban de DEL WS2812B depuis un Raspberry Pi

> **Auteur de la bibliothèque `sapin` : Bastien Fortier.** Publiée sous la licence [GNU GPL v3 ou ultérieure](libsapin/LICENSE).
> Ce dossier contient la bibliothèque, sa documentation d'utilisation et des programmes d'exemple pour le cours 420-313-RI.

> ⚠️ **Avertissement : l'utilisation de cette bibliothèque est à vos risques et périls.** Elle est fournie telle quelle, sans aucune garantie. L'auteur et l'enseignant ne peuvent être tenus responsables des dommages au matériel (Raspberry Pi, ruban de DEL, alimentation), des pertes de données ou de tout autre problème découlant de son utilisation.

| Dossier | Contenu |
| --- | --- |
| [`dist/`](dist/) | Paquet Python prêt à installer (`.whl`, Raspberry Pi 64 bits) |
| [`libsapin/`](libsapin/) | Code source de la bibliothèque (Rust + liaison Python) |
| [`exemples/`](exemples/) | Programmes d'exemple testés sur un Raspberry Pi 4 |

## Bibliothèque proposée, mais pas obligatoire

`sapin` est la bibliothèque **proposée** pour le projet final. Vous pouvez aussi utiliser une bibliothèque **NeoPixel** (`rpi_ws281x` ou `adafruit-circuitpython-neopixel` en Python, `rpi-ws281x` en Node.js), documentée à l'[annexe E du projet final](../projet-final/annexe-e-neopixel/README.md). Attention : le branchement change.

| | `sapin` (proposée) | NeoPixel |
| --- | --- | --- |
| Broche de données | **19** (GPIO10, SPI0 MOSI) | **12** (GPIO18, PWM) |
| Droits | aucun sudo | sudo requis |
| Langages | Python | Python, JavaScript |

Comparaison complète : [annexe G, section G.0](../projet-final/annexe-g-filage-sapin/README.md).

`sapin` est une bibliothèque Python (cœur en Rust) qui envoie des trames complètes à un ruban de DEL adressables WS2812B par le bus **SPI0** du Raspberry Pi. Comme elle passe par `/dev/spidev0.0`, **aucun sudo n'est requis**.

## Branchement

| Fonction | Broche physique du Pi | GPIO | Côté ruban |
| --- | --- | --- | --- |
| Données | **19** | GPIO10 (SPI0 MOSI) | DIN, via un convertisseur de niveau 3,3 V → 5 V (recommandé) ou une résistance de 330 Ω |
| Masse | 6 (ou tout autre GND) | GND | GND du ruban **et** de l'alimentation |
| 5 V | alimentation externe | – | +5V (le 5 V du Pi suffit seulement pour environ 10 DEL) |

> ⚠️ Avec `sapin`, la broche 12 (GPIO18) des tutoriels NeoPixel **ne fonctionne pas** : utilisez la broche 19.

Schéma complet, alimentation et dépannage : [annexe G du projet final](../projet-final/annexe-g-filage-sapin/README.md).

## Préparer le Raspberry Pi

```bash
# 1. Activer le SPI (puis redémarrer)
echo "dtparam=spi=on" | sudo tee -a /boot/firmware/config.txt
sudo reboot

# 2. Donner accès au SPI à votre utilisateur (une seule fois, puis se reconnecter)
sudo usermod -aG spi,dialout $USER
```

## Installation

### Option 1 : paquet prêt à installer (recommandé)

Le paquet de [`dist/`](dist/) fonctionne sur un Raspberry Pi avec un système **64 bits** (aarch64) et Python 3.9 ou plus récent.

```bash
git clone https://github.com/dbrouillette/a2026_reseautique.git
cd a2026_reseautique/sapin
python3 -m venv ~/sapin-venv
~/sapin-venv/bin/pip install dist/sapin-0.1.0-cp39-abi3-manylinux_2_34_aarch64.whl
~/sapin-venv/bin/python exemples/test_led.py --leds 60
```

### Option 2 : compiler à partir des sources

Il faut Rust 1.88 ou plus récent ([rustup.rs](https://rustup.rs)) et `maturin`.

```bash
cd a2026_reseautique/sapin/libsapin
python3 -m venv .venv
.venv/bin/pip install maturin
.venv/bin/maturin build --release      # crée le .whl dans target/wheels/
~/sapin-venv/bin/pip install target/wheels/sapin-*.whl
```

Les tests indépendants du matériel se lancent avec `cargo test`.

### Serveur TCP intégré (port 4242)

Le paquet est compilé avec l'option `tcp-server` (voir `pyproject.toml`). Chaque `Guirlande(...)` démarre donc aussi un **serveur TCP sur le port 4242**, qui permet de piloter le ruban à distance (protocole dans [`libsapin/src/tcp.rs`](libsapin/src/tcp.rs)). Conséquences :

- une deuxième application qui ouvre la guirlande échoue avec `OSError: [Errno 98]` (port déjà utilisé) ;
- pour une version sans serveur réseau, retirez `"tcp-server"` de la ligne `features` de `pyproject.toml`, puis recompilez (option 2).

## Utilisation

```python
from time import sleep
from sapin import Guirlande

g = Guirlande(nombre_lumieres=60)          # nombre de DEL du ruban
try:
    g.tout_allumer(couleur=(255, 0, 0))    # toute la barre en rouge
    sleep(1)
    g.allumer(indice=0, couleur=(0, 255, 0))
    g.eteindre(indice=0)
    g.jouer_sequence(etapes=[(i, (0, 0, 120), 20) for i in range(60)])
finally:
    g.tout_eteindre()
```

| Méthode | Effet |
| --- | --- |
| `Guirlande(nombre_lumieres)` | Ouvre le ruban (DEL numérotées à partir de 0) |
| `allumer(indice, couleur)` | Allume une DEL, couleur `(rouge, vert, bleu)` de 0 à 255 |
| `eteindre(indice)` | Éteint une DEL |
| `tout_allumer(couleur)` | Toute la barre d'une couleur |
| `tout_eteindre()` | Éteint toute la barre |
| `jouer_sequence(etapes)` | Suite de triplets `(indice, couleur_ou_None, durée_ms)` |

### À savoir

- Chaque appel envoie une trame complète, ce qui prend environ 8 ms pour 240 DEL. Changer les 240 DEL une à une prend donc environ 2 s. Privilégiez `tout_allumer` et les effets localisés.
- Une seule application peut contrôler le ruban à la fois. Une deuxième instance échoue avec `OSError: [Errno 98]` (voir le serveur TCP ci-dessus).
- Limite : 433 DEL par ruban (trame de 192 octets fixes + 9 octets par DEL, tampon SPI de 4096 octets). Voir [`libsapin/docs/python.md`](libsapin/docs/python.md) pour aller au-delà.
- Si le ruban n'est pas alimenté, aucune erreur n'est signalée, puisque le signal part sans retour.

## Exemples

Dans [`exemples/`](exemples/) (testés sur un Raspberry Pi 4 avec 240 DEL) :

| Fichier | Description |
| --- | --- |
| `test_led.py` | Test de base : couleurs, une DEL à la fois, chenillard, arc-en-ciel |
| `test_extremes.py` | Tout allumé / tout éteint à pleine intensité en R, G, B et blanc (`--blanc-max` pour limiter le courant) |
| `round_robin.py` | Une DEL fait le tour de la barre, nouvelle couleur à chaque tour |
| `rr.sh` | Démarrer / arrêter `round_robin.py` en arrière-plan (`./rr.sh start\|stop\|restart\|status`) |
| `vive_le_vent.py` | Petit spectacle de lumières sur le refrain de « Vive le vent » (`--bpm`, `--tours`, `--lum`) |

```bash
python exemples/test_led.py --leds 60
python exemples/vive_le_vent.py --leds 240 --bpm 120
```

## Licence

La bibliothèque `sapin` ([`libsapin/`](libsapin/) et le paquet de [`dist/`](dist/)) est © 2026 Bastien Fortier, distribuée sous la licence **GNU General Public License, version 3 ou ultérieure** (GPL-3.0-or-later). Texte complet : [`libsapin/LICENSE`](libsapin/LICENSE).

En résumé : vous pouvez utiliser, étudier, modifier et redistribuer la bibliothèque. Si vous distribuez une version modifiée, ou un programme qui l'intègre, vous devez le faire sous la même licence et en fournir le code source.
