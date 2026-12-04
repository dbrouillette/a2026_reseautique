# 420-313-RI – Réseautique (Automne 2026)

Ce dépôt contient les ressources publiques du cours de réseautique.

| Dossier | Contenu |
| --- | --- |
| [`projet-final/`](projet-final/README.md) | Énoncé du projet final « Sapin de Noël » : grille de correction, plan d'adressage, routeur inter-planétaire, exemples de code et filage du ruban de DEL (annexes A à G) |
| [`sapin/`](sapin/README.md) | Bibliothèque `sapin` de **Bastien Fortier** (licence GPL v3 ou ultérieure) pour piloter un ruban de DEL WS2812B depuis un Raspberry Pi, avec des programmes d'exemple |
| [`examen synthèse/`](examen%20synth%C3%A8se/consignes.md) | Consignes de l'examen synthèse : date, locaux, pondération, matériel permis et interdit, déroulement des parties théorique (Moodle) et pratique (Packet Tracer), conseils de préparation |

## Démarrage rapide (sapin)

1. Brancher le ruban : données sur la **broche 19 (GPIO10, SPI0 MOSI)**, GND commun, alimentation 5 V externe. Voir l'[annexe G](projet-final/annexe-g-filage-sapin/README.md).
2. Activer le SPI sur le Pi (`dtparam=spi=on` dans `/boot/firmware/config.txt`).
3. Installer la bibliothèque et lancer un exemple : voir [`sapin/README.md`](sapin/README.md).
