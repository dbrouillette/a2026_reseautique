<p align="center"><img src="images/banniere-noel.svg" alt="Joyeux Noël ! Projet final Sapin de Noël" width="900"></p>

# Projet final

420-313-RI – Réseautique - Automne 2026

*Date de remise : Jeudi le 18 décembre à 16h00*

*55 points*

*Le tout doit être réalisé en équipe de 4 personnes maximum.*

> **Rappel – travail d’équipe :** le projet doit réellement être fait en équipe. N’inscrivez sur le travail que le nom des membres qui y ont participé. Inscrire le nom d’une personne qui n’a pas contribué au travail constitue du plagiat.

## Mise en contexte

![Une image contenant sapin, arbre, décoration de Noël, intérieur](images/figure-1.png)

*Figure 1: Image de votre futur projet de réseautique*

Vous venez d’être engagé comme expert en réseautique. Votre employeur est une entreprise innovante, encore méconnue du grand public. Son siège social est situé au pôle Nord.

Votre mandat est de concevoir et de monter son tout nouveau réseau. Ce réseau est réparti entre deux ateliers. L’atelier du pôle Nord fonctionne en IPv4 et héberge les serveurs. L’atelier du pôle Sud fonctionne en IPv6.

Le réseau doit offrir quatre services aux utilisateurs. Le premier est un site web statique qui présente les manuels d’instructions de l’atelier. Ce site répond à l’adresse [manuels.atelier.polenord.local](http://manuels.atelier.polenord.local). Le deuxième est un service DNS et DHCP, hébergé sur le serveur 10.N.100.30. Le troisième est un service SSH, telnet et FTP pour gérer et transférer des fichiers. Il est offert par le serveur web ([manuels.atelier.polenord.local](http://manuels.atelier.polenord.local)). Le dernier est un service client-serveur privé, conforme au modèle OSI. Il sert à gérer l’affichage lumineux d’un sapin de Noël connecté. Ce service répond au nom [sapin.atelier.polenord.local](http://sapin.atelier.polenord.local).

Les sections et les annexes qui suivent donnent les détails de chaque service. Elles décrivent aussi l’équipement, le plan d’adressage et le raccordement au routeur inter-planétaire. Enfin, elles présentent les critères d’évaluation.

La topologie du réseau à mettre en place est présentée ci-dessous :

![drawing](images/figure-2.png)

Votre projet devra être fait en 2 parties.

- Il y aura une partie virtuelle réalisée dans l’outil PacketTracer permettant de prouver que votre adressage et vos configurations de base fonctionnent bien. Toutefois, le service de gestion du sapin de Noël ne pourra pas être réalisé dans packet tracer.
- Par la suite, il y aura une partie physique pour lequel vous configurerez votre propre réseau et vos serveurs dans un environnement réel. Avant d’entamer la partie pratique de votre exercice, vous devrez faire approuver votre partie théorique par votre enseignant.

## Grille de correction du projet (55 points):

**RAPPORT FINAL DU PROJET**(15 points):

- La **topologie logique de votre réseau** (2 points)
- Un **tableau d’adressage des hôtes** sur votre réseau (nom de l’ordinateur ou serveur, adresse IP, masque de sous-réseau) (3 points).
- Un document résumant **les tests fonctionnels** permettant de démontrer que votre architecture est fonctionnelle et qu’elle répond aux besoins du devis. (5 points)
- **Un procédurier** démontrant les configurations nécessaires de votre projet (5 points)

- **Mise en place de l’environnement théorique** (15 points) :
  - Plan d’adressage des hôtes (2 points)
  - Topologie réseau (2 points)
  - Table de routage appliquée à chacun des routeurs (2 points)
  - L’ordinateur en provenance du pôle Sud peut accéder au serveur web situé au pôle Nord à partir de l’adresse DNS [manuels.atelier.polenord.local](http://manuels.atelier.polenord.local) (4 points).
  - L’ordinateur en provenance du pôle Sud peut accéder (faire un ping) à l’ordinateur situé au pôle Nord (2 points).
  - L’ordinateur du pôle Nord obtient automatiquement ses configurations réseau d’un service DHCP (3 points).
  - L’ordinateur du pôle Sud obtient son adresse IPv6 du routeur du pôle Sud (3 points bonis).
- **Mise en place de l’environnement pratique** (18 points) :
  - Plan d’adressage des hôtes du réseau (2 points)
  - Topologie du réseau (2 points)
  - Table de routage appliquée aux routeurs (2 points)
  - L’ordinateur en provenance du pôle Sud peut accéder au serveur web situé au pôle Nord à partir de l’adresse DNS [manuels.atelier.polenord.local](http://manuels.atelier.polenord.local) (5 points).
  - Le serveur web de l’entreprise permet d’accueillir un service SSH pour le gérer à distance le serveur du sapin de Noël (2 points).
  - Le serveur web de l’entreprise permet de transférer des fichiers de façon sécurisés (2 points).
  - L’attribution automatique des adresses IP est fonctionnelle (3 points)
  - Votre service de gestion du sapin de Noël doit respecter les spécifications suivantes (7 points):
    - Le serveur doit s’exécuter sur le Raspberry Pi relié au sapin. Le client doit permettre à un utilisateur d’envoyer des commandes au sapin à travers le réseau et afficher la réponse du serveur.
    - Il doit être disponible via une adresse IPv4 située sur le réseau du pôle Nord et répondre au nom de domaine : **sapin.atelier.polenord.local.**
    - Il doit implémenter les 7 couches du modèle OSI. C’est à dire :
      - Il doit utiliser la couche physique : en plus du lien réseau, le serveur pilote le ruban de DEL adressables (ex. WS2812B) branché sur les broches GPIO du Raspberry Pi.
      - Il doit passer sur une trame, un paquet et un segment pour la communication entre le client et le serveur.
      - L’équipe choisit elle-même le port de communication de son service ; ce port ne doit pas être un port réservé (plage 0 à 1023).
      - Il doit gérer la session de communication à l’aide d’un mot de passe sécurisé avant de pouvoir envoyer des commandes au sapin.
      - Couche présentation : votre équipe choisit l’une des deux options suivantes. Option 1 : implémenter 2 méthodes d’encryption manuelle, au choix parmi ces 5 : décalage de César, substitution, Vigenère, transposition et XOR. Option 2 : implémenter 3 méthodes de compression (par exemple : RLE, dictionnaire, Huffman). Les commandes et les réponses échangées entre le client et le serveur doivent passer par les méthodes choisies. Un exemple d’utilisation en Python et en JavaScript (avec la chaîne « les carottes sont cuites ») est fourni à l’[annexe C](annexe-c-couche-presentation/README.md).
      - La couche application de votre service doit interpréter les commandes envoyées par le client et les convertir en affichage sur le sapin. Elle doit minimalement gérer les codes suivants pour éviter à l’utilisateur de réécrire les mêmes informations plusieurs fois :

        | **Code** | **Effet sur le sapin** |
        |---|---|
        | noel | Alterner les DEL en rouge et en vert |
        | arc | Afficher une animation arc-en-ciel |
        | neige | Faire scintiller les DEL en blanc |
        | on / off | Allumer / éteindre le sapin |
        | couleur \[nom\] | Afficher une couleur unie (ex. : couleur bleu) |

      - Le serveur doit refuser toute commande invalide et retourner au client un message confirmant l’état actuel du sapin (allumé ou éteint, couleur ou animation en cours).

## Conception du sapin

> [!CAUTION]
> **NE JAMAIS brancher les broches GPIO du Raspberry Pi avec des pinces crocodiles.** Elles glissent facilement et peuvent toucher deux broches voisines (par exemple le 5 V et une broche GPIO de 3,3 V) : cela augmente considérablement les chances de faire sauter le Raspberry Pi. Utilisez des fils Dupont femelles enfichés directement sur les broches.

Chaque équipe fabrique le sapin qu’elle veut ; aucune impression 3D n’est exigée. Le sapin doit respecter les dimensions maximales suivantes :

| **Dimension** | **Maximum** |
|---|---|
| Hauteur | 10 pouces (25,4 cm) |
| Largeur | 10 pouces (25,4 cm) |
| Profondeur | 10 pouces (25,4 cm) |

Pour garder les choses simples, vous pouvez par exemple prendre une boîte de carton vide et coller la bande de DEL sur sa structure. Un concours du plus beau sapin, voté par les étudiants de troisième année, récompensera le plus réussi (voir la section Points bonis).

## Points bonis – installation et Capture de sapin (CTF)

> **Mise à jour du 16 décembre :** en raison d’un retard dans la livraison et l’installation des sapins, le lancement du volet cybersécurité (CTF) est repoussé au **jeudi 17 décembre à 8 h**. Seules les équipes dont le sapin est **installé et fonctionnel** à ce moment pourront participer aux points bonis.

Ces points bonis s’ajoutent par-dessus la note du projet (qui compte pour 10 % de la session) et offrent une occasion de remonter votre résultat dans le cours. L’installation et la démonstration fonctionnelle de votre propre sapin rapportent **5 points bonis**. Le choix du sapin est laissé à l’équipe ; le plus beau sapin, élu par vote des étudiants de troisième année, rapporte **5 points bonis** supplémentaires.

Une fois la partie pratique approuvée, les équipes peuvent s’affronter dans un petit jeu de type **capture the flag** (CTF). Le but : prendre le contrôle du sapin d’une équipe adverse à travers le routeur inter-planétaire.

**Règles :**

- Pour qu’une prise de contrôle soit validée, l’équipe doit faire **« flasher » le sapin adverse en rouge à chaque seconde**, de façon continue, comme preuve visible de la capture.
- Un total de **40 points bonis** est offert à l’ensemble des équipes, attribué selon le principe « premier arrivé, premier servi » jusqu’à épuisement des points.
- Une équipe qui réussit à prendre le contrôle d’un sapin adverse gagne **10 points bonis**. Si elle se fait prendre, elle **perd ces 10 points**, qui sont alors attribués à l’équipe qui l’a attrapée (voir l’[annexe F](annexe-f-securite-ctf/README.md) sur le honeypot).
- Dès qu’un sapin est capturé, il n’est plus disponible : il ne peut plus être capturé par les autres équipes.
- Vous ne pouvez viser que les sapins des autres équipes, via le routeur inter-planétaire, et uniquement pendant la période prévue par l’enseignant. Protégez aussi votre propre sapin.

**Validation et intégrité du concours :**

- Les mots de passe et les ports sont réinitialisés au début de la période supervisée : tout secret partagé à l’avance est sans effet.
- Chaque capture (ou détection par honeypot) doit être accompagnée du **gabarit de preuve technique fourni ([annexe H](annexe-h-gabarit-preuve-ctf/README.md))**, démontrant comment le flux a été intercepté et déchiffré, et incluant le jeton déposé par l’enseignant sur le sapin.
- Les points ne sont accordés que par l’enseignant, sur preuve ; une seule capture est comptée par paire d’équipes (attaquant → cible).
- Échanger, vendre ou recevoir du code source ou des mots de passe constitue un manquement à l’intégrité académique et est traité comme tel.

En terminant, ceci est une simulation donc nul besoin de vous rendre au pôle Sud pour installer le routeur et le commutateur du pôle Sud, on le fera dans le même local.

## Annexes

Chaque annexe est dans son propre répertoire :

| Annexe | Fichiers de code |
|---|---|
| [Annexe A – Résumé du protocole (modèle OSI)](annexe-a-protocole-osi/README.md) | – |
| [Annexe B – Plan d’adressage](annexe-b-plan-adressage/README.md) | – |
| [Annexe C – Exemples de code (couche présentation)](annexe-c-couche-presentation/README.md) | [`encryption_5_methodes.js`](annexe-c-couche-presentation/encryption_5_methodes.js), [`encryption_5_methodes.py`](annexe-c-couche-presentation/encryption_5_methodes.py), [`presentation.js`](annexe-c-couche-presentation/presentation.js), [`presentation.py`](annexe-c-couche-presentation/presentation.py) |
| [Annexe D – Exemple de client / serveur](annexe-d-client-serveur/README.md) | [`client.js`](annexe-d-client-serveur/client.js), [`client.py`](annexe-d-client-serveur/client.py), [`serveur.js`](annexe-d-client-serveur/serveur.js), [`serveur.py`](annexe-d-client-serveur/serveur.py) |
| [Annexe E – Alternative NeoPixel (rpi\_ws281x) : branchement et programme](annexe-e-neopixel/README.md) | [`animations.js`](annexe-e-neopixel/animations.js), [`animations.py`](annexe-e-neopixel/animations.py), [`neopixel_clignoter.js`](annexe-e-neopixel/neopixel_clignoter.js), [`neopixel_clignoter.py`](annexe-e-neopixel/neopixel_clignoter.py) |
| [Annexe F – Sécurité du CTF : honeypot et prise de contrôle](annexe-f-securite-ctf/README.md) | – |
| [Annexe G – Filage du sapin (montage validé avec la bibliothèque sapin)](annexe-g-filage-sapin/README.md) | [`exemple_sapin.py`](annexe-g-filage-sapin/exemple_sapin.py) |
| [Annexe H – Gabarit de preuve technique (CTF)](annexe-h-gabarit-preuve-ctf/README.md) | [`gabarit-preuve-ctf.docx`](annexe-h-gabarit-preuve-ctf/gabarit-preuve-ctf.docx), [`gabarit-preuve-ctf.pdf`](annexe-h-gabarit-preuve-ctf/gabarit-preuve-ctf.pdf) |
