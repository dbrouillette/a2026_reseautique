# Projet final

420-313-RI – Réseautique - Automne 2026

*Date de remise : Jeudi le 18 décembre à 16h00*

*55 points*

*Le tout doit être réalisé en équipe de 4 personnes maximum.*

## Mise en contexte

![Une image contenant sapin, arbre, décoration de Noël, intérieur](images/figure-1.png)

*Figure 1: Image de votre futur projet de réseautique*

Vous venez d’être engagé comme expert en réseautique par une entreprise innovante, encore méconnue du grand public, dont le siège social est situé au pôle Nord. Votre mandat est de concevoir et de monter son tout nouveau réseau, réparti entre deux ateliers distincts : l’atelier du pôle Nord, en IPv4, qui héberge les serveurs, et l’atelier du pôle Sud, en IPv6. Le réseau doit offrir aux utilisateurs un site web statique présentant les manuels d’instructions de l’atelier (qui répond à une adresse DNS), un service DNS et DHCP, un service SSH, telnet et FTP pour la gestion et le transfert de fichiers, ainsi qu’un service client-serveur privé, respectant le modèle OSI, pour gérer l’affichage lumineux d’un sapin de Noël connecté. Les détails de chaque service, l’équipement, le plan d’adressage, le raccordement au routeur inter-planétaire et les critères d’évaluation sont précisés dans les sections et les annexes qui suivent.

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

**Mise en place de l’environnement théorique** (15 points):

  - Plan d’adressage des hôtes (2 points)
  - Topologie réseau (2 points)
  - Table de routage appliquée à chacun des routeurs (2 points)
  - L’ordinateur en provenance du pôle Sud peut accéder au serveur web situé au pôle Nord à partir de l’adresse DNS [www.projet.departement.local](http://www.projet.departement.local) (4 points).
  - L’ordinateur en provenance du pôle Sud peut accéder (faire un ping) à l’ordinateur situé au pôle Nord (2 points).
  - L’ordinateur du pôle Nord obtient automatiquement ses configurations réseau d’un service DHCP (3 points).
  - L’ordinateur du pôle Sud obtient son adresse IPv6 du routeur du pôle Sud (3 points bonis).
- **Mise en place de l’environnement pratique** (18 points) :
  - Plan d’adressage des hôtes du réseau (2 points)
  - Topologie du réseau (2 points)
  - Table de routage appliquée aux routeurs (2 points)
  - L’ordinateur en provenance du pôle Sud peut accéder au serveur web situé au pôle Nord à partir de l’adresse DNS [www.projet.departement.local](http://www.projet.departement.local) (5 points).
  - Le serveur web de l’entreprise permet d’accueillir un service SSH pour le gérer à distance le serveur du sapin de Noël (2 points).
  - Le serveur web de l’entreprise permet de transférer des fichiers de façon sécurisés (2 points).
  - L’attribution automatique des adresses IP est fonctionnelle (3 points)
  - Votre service de gestion du sapin de Noël doit respecter les spécifications suivantes (7 points):
    - Le serveur doit s’exécuter sur le Raspberry Pi relié au sapin. Le client doit permettre à un utilisateur d’envoyer des commandes au sapin à travers le réseau et afficher la réponse du serveur.
    - Il doit être disponible via une adresse IPv4 située sur le réseau du pôle Nord et répondre au nom de domaine : **sapin.departement.local.**
    - Il doit implémenter les 7 couches du modèle OSI. C’est à dire :
      - Il doit utiliser la couche physique : en plus du lien réseau, le serveur pilote le ruban de DEL adressables (ex. WS2812B) branché sur les broches GPIO du Raspberry Pi.
      - Il doit passer sur une trame, un paquet et un segment pour la communication entre le client et le serveur.
      - L’équipe choisit elle-même le port de communication de son service ; ce port ne doit pas être un port réservé (plage 0 à 1023).
      - Il doit gérer la session de communication à l’aide d’un mot de passe sécurisé avant de pouvoir envoyer des commandes au sapin.
      - Couche présentation : votre équipe choisit soit d’implémenter 5 méthodes d’encryption manuelle (par exemple : décalage de César, substitution, Vigenère, transposition, XOR), soit 3 méthodes de compression (par exemple : RLE, dictionnaire, Huffman). Les commandes et les réponses échangées entre le client et le serveur doivent passer par la ou les méthodes choisies. Un exemple d’utilisation en Python et en JavaScript (avec la chaîne « les carottes sont cuites ») est fourni en annexe.
      - La couche application de votre service doit interpréter les commandes envoyées par le client et les convertir en affichage sur le sapin. Elle doit minimalement gérer les codes suivants pour éviter à l’utilisateur de réécrire les mêmes informations plusieurs fois :

| Code | Effet sur le sapin |
|---|---|
| noel | Alterner les DEL en rouge et en vert |
| arc | Afficher une animation arc-en-ciel |
| neige | Faire scintiller les DEL en blanc |
| on / off | Allumer / éteindre le sapin |
| couleur \[nom\] | Afficher une couleur unie (ex. : couleur bleu) |

- Le serveur doit refuser toute commande invalide et retourner au client un message confirmant l’état actuel du sapin (allumé ou éteint, couleur ou animation en cours).

## Conception du sapin

Chaque équipe fabrique le sapin qu’elle veut ; aucune impression 3D n’est exigée. Le sapin doit respecter les dimensions maximales suivantes : hauteur maximale de 10 pouces, largeur et profondeur maximales de 10 pouces. Pour garder les choses simples, vous pouvez par exemple prendre une boîte de carton vide et coller la bande de DEL sur sa structure. Un concours du plus beau sapin, voté par les étudiants de troisième année, récompensera le plus réussi (voir la section Points bonis).

## Points bonis – installation et Capture de sapin (CTF)

Ces points bonis s’ajoutent par-dessus la note du projet (qui compte pour 10 % de la session) et offrent une occasion de remonter votre résultat dans le cours. L’installation et la démonstration fonctionnelle de votre propre sapin rapportent **5 points bonis**. Le choix du sapin est laissé à l’équipe ; le plus beau sapin, élu par vote des étudiants de troisième année, rapporte **5 points bonis** supplémentaires.

Une fois la partie pratique approuvée, les équipes peuvent s’affronter dans un petit jeu de type **capture the flag** (CTF). Le but : prendre le contrôle du sapin d’une équipe adverse à travers le routeur inter-planétaire.

**Règles :**

- Pour qu’une prise de contrôle soit validée, l’équipe doit faire **« flasher » le sapin adverse en rouge à chaque seconde**, de façon continue, comme preuve visible de la capture.
- Un total de **40 points bonis** est offert à l’ensemble des équipes, attribué selon le principe « premier arrivé, premier servi » jusqu’à épuisement des points.
- Une équipe qui réussit à prendre le contrôle d’un sapin adverse gagne **10 points bonis**. Si elle se fait prendre, elle **perd ces 10 points**, qui sont alors attribués à l’équipe qui l’a attrapée (voir l’annexe sur le honeypot).
- Dès qu’un sapin est capturé, il n’est plus disponible : il ne peut plus être capturé par les autres équipes.
- Vous ne pouvez viser que les sapins des autres équipes, via le routeur inter-planétaire, et uniquement pendant la période prévue par l’enseignant. Protégez aussi votre propre sapin.

**Validation et intégrité du concours :**

- Les mots de passe et les ports sont réinitialisés au début de la période supervisée : tout secret partagé à l’avance est sans effet.
- Chaque capture (ou détection par honeypot) doit être accompagnée du **gabarit de preuve technique fourni**, démontrant comment le flux a été intercepté et déchiffré, et incluant le jeton déposé par l’enseignant sur le sapin.
- Les points ne sont accordés que par l’enseignant, sur preuve ; une seule capture est comptée par paire d’équipes (attaquant → cible).
- Échanger, vendre ou recevoir du code source ou des mots de passe constitue un manquement à l’intégrité académique et est traité comme tel.

En terminant, ceci est une simulation donc nul besoin de vous rendre au pôle Sud pour installer le routeur et le commutateur du pôle Sud, on le fera dans le même local.

## Annexe A – Résumé du protocole (modèle OSI)

Votre équipe programme uniquement les couches 5, 6 et 7. Les couches 1 à 4 (sous la couche session) sont réalisées par défaut et gérées par l’équipement réseau en place et la pile TCP/IP du système.

| **Couche** | **Ce que le protocole doit faire** | **Réalisé par** |
|---|---|---|
| **7 – Application** | Interpréter les commandes reçues et les convertir en affichage sur le sapin ; gérer les codes (noel, arc, neige, on/off, couleur \[nom\]) ; refuser les commandes invalides et renvoyer l’état du sapin. | Équipe (à coder) |
| **6 – Présentation** | Chiffrer ou compresser les messages avant l’envoi : 5 méthodes d’encryption manuelle OU 3 méthodes de compression. | Équipe (à coder) |
| **5 – Session** | Ouvrir la session avec un mot de passe sécurisé avant d’accepter des commandes ; maintenir la session de communication. | Équipe (à coder) |
| **4 – Transport** | Segment TCP sur le port choisi par l’équipe (non réservé, > 1023), connexion fiable entre le client et le serveur. | Par défaut (sockets / pile TCP du système) |
| **3 – Réseau** | Paquet IP, adressage et routage (IPv4 / IPv6) jusqu’au bon hôte. | Par défaut (système + routeurs) |
| **2 – Liaison** | Trame Ethernet, adresses MAC, commutation. | Par défaut (commutateurs Cisco 2960) |
| **1 – Physique** | Signal électrique sur le câble UTP Cat5e ; côté sapin, le Raspberry Pi pilote le ruban de DEL (voir annexe E). | Par défaut (réseau) + matériel du sapin |

## Annexe B – Plan d’adressage

N représente votre numéro d’équipe (de 1 à 9). Toutes les adresses dépendent de N : remplacez N par votre numéro partout dans le plan et dans les commandes.

Pour éviter les collisions entre les équipes, chaque équipe utilise le 3e octet .100 pour l’atelier du pôle Nord et .200 pour l’atelier du pôle Sud ; le numéro d’équipe N occupe le 2e octet.

Un seul routeur par équipe est branché sur le routeur inter-planétaire : le routeur du pôle Nord (Router0), situé dans l’atelier du pôle Nord. L’atelier du pôle Sud rejoint le routeur inter-planétaire en passant par le lien UTP interne, puis par le routeur du pôle Nord.

**Exemple pour l’équipe 3 :** 10.N.100.0 devient 10.3.100.0 ; 2001:DB8:ACAD:N2:: devient 2001:DB8:ACAD:32:: ; 172.31.0.N devient 172.31.0.3.

### Les réseaux de l’équipe N

| **Réseau** | **Pile** | **Adresse réseau / préfixe** | **Passerelle** |
|---|---|---|---|
| Atelier du pôle Nord (serveurs, sapin, PC A) | IPv4 | 10.N.100.0 /24 | 10.N.100.1 (Router0) |
| Atelier du pôle Sud (PC H) | IPv4 + IPv6 | 10.N.200.0 /24 2001:DB8:ACAD:N2::/64 | 10.N.200.1 / ::1 (Router1) |
| Lien UTP Router0–Router1 | IPv4 | 10.N.0.0 /30 | — |
| Lien vers le routeur inter-planétaire (4850), porté par Router0 | IPv4 | 172.31.0.0 /24 | 172.31.0.254 (4850) |

### Adressage des hôtes et des interfaces (équipe N)

| **Appareil** | **Interface** | **Adresse IPv4** | **Masque** | **Adresse IPv6 / préfixe** | **Passerelle** |
|---|---|---|---|---|---|
| Router0 (pôle Nord) | G0/0/0 – LAN pôle Nord | 10.N.100.1 | /24 | — | — |
| Router0 | G0/0/1 – UTP vers Router1 | 10.N.0.1 | /30 | — | — |
| Router0 | G0/0/2 – inter-planétaire | 172.31.0.N | /24 | — | 172.31.0.254 |
| Router1 (pôle Sud) | G0/0/0 – LAN pôle Sud | 10.N.200.1 | /24 | 2001:DB8:ACAD:N2::1/64 | — |
| Router1 | G0/0/1 – UTP vers Router0 | 10.N.0.2 | /30 | — | — |
| Serveur web (manuels de l’atelier) | eth0 | 10.N.100.10 | /24 | — | 10.N.100.1 |
| Serveur sapin (Raspberry Pi) | eth0 | 10.N.100.20 | /24 | — | 10.N.100.1 |
| Serveur DHCP / DNS | eth0 | 10.N.100.30 | /24 | — | 10.N.100.1 |
| PC A (pôle Nord) | eth0 | DHCP 10.N.100.100–110 | /24 | — | 10.N.100.1 |
| PC H (pôle Sud) | eth0 | 10.N.200.10 | /24 | 2001:DB8:ACAD:N2::H | 10.N.200.1 / ::1 |
| Switch0 / Switch1 | gestion | 10.N.100.2 / 10.N.200.2 | /24 | — | 10.N.100.1 |
| Avaya 4850 (inter-planétaire) | VLAN 100 | 172.31.0.254 | /24 | — | — |

### Récapitulatif des réseaux par équipe (1 à 9)

| **Équipe N** | **Pôle Nord IPv4** | **Pôle Sud IPv4** | **Pôle Sud IPv6** | **Lien UTP** | **Vers 4850** |
|---|---|---|---|---|---|
| 1 | 10.1.100.0 /24 | 10.1.200.0 /24 | 2001:DB8:ACAD:12::/64 | 10.1.0.0 /30 | 172.31.0.1 |
| 2 | 10.2.100.0 /24 | 10.2.200.0 /24 | 2001:DB8:ACAD:22::/64 | 10.2.0.0 /30 | 172.31.0.2 |
| 3 | 10.3.100.0 /24 | 10.3.200.0 /24 | 2001:DB8:ACAD:32::/64 | 10.3.0.0 /30 | 172.31.0.3 |
| 4 | 10.4.100.0 /24 | 10.4.200.0 /24 | 2001:DB8:ACAD:42::/64 | 10.4.0.0 /30 | 172.31.0.4 |
| 5 | 10.5.100.0 /24 | 10.5.200.0 /24 | 2001:DB8:ACAD:52::/64 | 10.5.0.0 /30 | 172.31.0.5 |
| 6 | 10.6.100.0 /24 | 10.6.200.0 /24 | 2001:DB8:ACAD:62::/64 | 10.6.0.0 /30 | 172.31.0.6 |
| 7 | 10.7.100.0 /24 | 10.7.200.0 /24 | 2001:DB8:ACAD:72::/64 | 10.7.0.0 /30 | 172.31.0.7 |
| 8 | 10.8.100.0 /24 | 10.8.200.0 /24 | 2001:DB8:ACAD:82::/64 | 10.8.0.0 /30 | 172.31.0.8 |
| 9 | 10.9.100.0 /24 | 10.9.200.0 /24 | 2001:DB8:ACAD:92::/64 | 10.9.0.0 /30 | 172.31.0.9 |

## Le routeur inter-planétaire (Avaya ERS 4850)

Le commutateur Avaya 4850 est un commutateur de couche 3 (Ethernet Routing Switch). Il sert de routeur inter-planétaire : chaque équipe y branche un seul routeur (son routeur du pôle Nord, Router0) et y pointe la route 10.0.0.0/8. Le routage entre les équipes se fait en IPv4, uniquement avec des routes statiques.

Le routeur inter-planétaire connaît chaque équipe grâce aux routes statiques /24 ci-dessous. De son côté, le routeur du pôle Nord de chaque équipe achèmine tout le réseau 10.0.0.0/8 vers le routeur inter-planétaire (voir « Côté de chaque équipe » plus bas).

### Configuration du 4850 (CLI Avaya)

```
enable
configure terminal
ip routing
vlan create 100 type port
vlan members add 100 1-9
interface vlan 100
 ip address 172.31.0.254 255.255.255.0
 exit
```

### Routes statiques (une paire par équipe)

```
ip route 10.1.100.0 255.255.255.0 172.31.0.1 1
ip route 10.1.200.0 255.255.255.0 172.31.0.1 1
ip route 10.2.100.0 255.255.255.0 172.31.0.2 1
ip route 10.2.200.0 255.255.255.0 172.31.0.2 1
ip route 10.3.100.0 255.255.255.0 172.31.0.3 1
ip route 10.3.200.0 255.255.255.0 172.31.0.3 1
ip route 10.4.100.0 255.255.255.0 172.31.0.4 1
ip route 10.4.200.0 255.255.255.0 172.31.0.4 1
ip route 10.5.100.0 255.255.255.0 172.31.0.5 1
ip route 10.5.200.0 255.255.255.0 172.31.0.5 1
ip route 10.6.100.0 255.255.255.0 172.31.0.6 1
ip route 10.6.200.0 255.255.255.0 172.31.0.6 1
ip route 10.7.100.0 255.255.255.0 172.31.0.7 1
ip route 10.7.200.0 255.255.255.0 172.31.0.7 1
ip route 10.8.100.0 255.255.255.0 172.31.0.8 1
ip route 10.8.200.0 255.255.255.0 172.31.0.8 1
ip route 10.9.100.0 255.255.255.0 172.31.0.9 1
ip route 10.9.200.0 255.255.255.0 172.31.0.9 1
```

### Côté de chaque équipe (routeurs Cisco de bordure)

Le routeur du pôle Nord (Router0) achèmine tout le réseau 10.0.0.0/8 vers le routeur inter-planétaire (172.31.0.254) ; l’adresse exacte du lien est fournie par l’enseignant.

```
! Router0 = routeur du pôle Nord (seul branché au routeur inter-planétaire)
ip route 10.0.0.0 255.0.0.0 172.31.0.254    ! vers les autres équipes
ip route 10.N.200.0 255.255.255.0 10.N.0.2  ! vers le réseau du pôle Sud
! Router1 = routeur du pôle Sud (tout par défaut vers le pôle Nord)
ip route 0.0.0.0 0.0.0.0 10.N.0.1
```

### Service DHCP / DNS (atelier du pôle Nord)

Le serveur DHCP distribue aux postes de l’atelier du pôle Nord : plage 10.N.100.100 à 10.N.100.110, masque /24, passerelle 10.N.100.1, serveur DNS 10.N.100.30. Le serveur DNS résout les noms de l’atelier (site web, sapin) vers les adresses 10.N.100.x.

### Remarque IPv4 / IPv6

Le plan entre équipes est en IPv4 : le 4850 fait du routage statique IPv4 simple, et le sapin comme les serveurs visés par les autres équipes (CTF) sont sur le réseau IPv4 du pôle Nord. L’atelier du pôle Sud est en double pile (IPv4 + IPv6) : l’IPv6 sert à l’interne de l’atelier, et l’IPv4 (.200) lui permet de joindre les autres équipes à travers le routeur inter-planétaire.

## Annexe C – Exemples de code (couche présentation)

Ces exemples sont fournis pour vous faire gagner du temps. La couche présentation est illustrée avec un chiffre de César (encryption) et un RLE (compression) sur la chaîne « les carottes sont cuites ». Adaptez-les à vos 5 méthodes d’encryption ou à vos 3 méthodes de compression.

### B.1 – Couche présentation en Python

```python
message = "les carottes sont cuites"

# --- Encryption manuelle : chiffre de César (décalage de 3) ---
def cesar(texte, d):
    r = ""
    for c in texte:
        if c.isalpha():
            base = ord('a') if c.islower() else ord('A')
            r += chr((ord(c) - base + d) % 26 + base)
        else:
            r += c
    return r

chiffre = cesar(message, 3)        # ohv fdurwwhv vrqw fxlwhv
clair   = cesar(chiffre, -3)       # les carottes sont cuites

# --- Compression : RLE (run-length encoding) ---
def rle(texte):
    r, i = "", 0
    while i < len(texte):
        n = 1
        while i + n < len(texte) and texte[i + n] == texte[i]:
            n += 1
        r += texte[i] + (str(n) if n > 1 else "")
        i += n
    return r

print(rle(message))                # les car o t2es sont cuites
```

### B.2 – Couche présentation en JavaScript

```javascript
const message = "les carottes sont cuites";

// --- Encryption manuelle : chiffre de César (décalage de 3) ---
function cesar(texte, d) {
  return [...texte].map(c => {
    const x = c.charCodeAt(0);
    if (c >= 'a' && c <= 'z')
      return String.fromCharCode((x - 97 + (d % 26 + 26)) % 26 + 97);
    if (c >= 'A' && c <= 'Z')
      return String.fromCharCode((x - 65 + (d % 26 + 26)) % 26 + 65);
    return c;
  }).join('');
}

const chiffre = cesar(message, 3);   // ohv fdurwwhv vrqw fxlwhv
const clair   = cesar(chiffre, -3);  // les carottes sont cuites

// --- Compression : RLE (run-length encoding) ---
function rle(texte) {
  let r = '', i = 0;
  while (i < texte.length) {
    let n = 1;
    while (texte[i + n] === texte[i]) n++;
    r += texte[i] + (n > 1 ? n : '');
    i += n;
  }
  return r;
}

console.log(rle(message));           // les car o t2es sont cuites
```

## Annexe D – Exemple de client / serveur

Serveur et client minimaux. Le port 4321 est utilisé ici à titre d’exemple : votre équipe choisit son propre port (non réservé). Le serveur demande un mot de passe (couche session), déchiffre le message (couche présentation) puis interprète la commande (couche application). Les sockets correspondent à la couche transport.

### C.1 – Serveur en Python

```python
import socket

HOTE, PORT, MDP = "0.0.0.0", 4321, "noel2026"

def cesar(t, d):
    r = ""
    for c in t:
        b = ord('a') if c.islower() else ord('A')
        r += chr((ord(c) - b + d) % 26 + b) if c.isalpha() else c
    return r

s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind((HOTE, PORT)); s.listen(1)
print("Serveur du sapin en ecoute sur le port", PORT)

while True:
    conn, adr = s.accept()
    with conn:
        conn.sendall(b"Mot de passe : ")
        if conn.recv(1024).decode().strip() != MDP:
            conn.sendall(b"Acces refuse\n"); continue
        conn.sendall(b"Connecte. Envoyez une commande.\n")
        data = conn.recv(1024).decode().strip()
        commande = cesar(data, -3)     # couche presentation
        print("Commande recue :", commande)
        conn.sendall(f"Sapin : {commande} applique\n".encode())
```

### C.2 – Client en Python

```python
import socket

def cesar(t, d):
    r = ""
    for c in t:
        b = ord('a') if c.islower() else ord('A')
        r += chr((ord(c) - b + d) % 26 + b) if c.isalpha() else c
    return r

s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
s.connect(("127.0.0.1", 4321))
print(s.recv(1024).decode(), end="")   # Mot de passe :
s.sendall(b"noel2026")
print(s.recv(1024).decode(), end="")   # Connecte...
s.sendall(cesar("noel", 3).encode())   # couche presentation
print(s.recv(1024).decode())
s.close()
```

### C.3 – Serveur en JavaScript (Node.js)

```javascript
const net = require('net');
const PORT = 4321, MDP = 'noel2026';
const cesar = (t, d) => [...t].map(c => {
  const x = c.charCodeAt(0);
  if (c >= 'a' && c <= 'z')
    return String.fromCharCode((x - 97 + (d % 26 + 26)) % 26 + 97);
  return c;
}).join('');

net.createServer(socket => {
  let etape = 0;
  socket.write('Mot de passe : ');
  socket.on('data', d => {
    const msg = d.toString().trim();
    if (etape === 0) {
      if (msg !== MDP) return socket.end('Acces refuse\n');
      etape = 1; socket.write('Connecte. Envoyez une commande.\n');
    } else {
      const commande = cesar(msg, -3);   // couche presentation
      console.log('Commande recue :', commande);
      socket.write(`Sapin : ${commande} applique\n`);
    }
  });
}).listen(PORT, () => console.log('Serveur sur le port', PORT));
```

### C.4 – Client en JavaScript (Node.js)

```javascript
const net = require('net');
const cesar = (t, d) => [...t].map(c => {
  const x = c.charCodeAt(0);
  if (c >= 'a' && c <= 'z')
    return String.fromCharCode((x - 97 + (d % 26 + 26)) % 26 + 97);
  return c;
}).join('');

const client = net.connect(4321, '127.0.0.1');
let etape = 0;
client.on('data', d => {
  process.stdout.write(d.toString());
  if (etape === 0) { client.write('noel2026'); etape = 1; }
  else if (etape === 1) { client.write(cesar('noel', 3)); etape = 2; }
  else client.end();
});
```

## Annexe E – Ruban de DEL : branchement et programme

Le sapin utilise un ruban de DEL adressables WS2812B (NeoPixel) piloté par le Raspberry Pi. Le signal de données part de la broche GPIO18 (broche physique 12) vers l’entrée DIN du ruban.

### E.1 – Schéma de branchement

![Picture 1428401309](images/figure-3.png)

Branchez la masse (GND) du Raspberry Pi, du ruban et de l’alimentation 5 V ensemble (masse commune). Pour plus d’une dizaine de DEL, utilisez une alimentation 5 V externe pour le ruban (ne tirez pas tout le courant du Pi). Ajoutez une résistance d’environ 330 Ω sur la ligne de données.

### E.2 – Programme en Python (rpi\_ws281x)

Installation : sudo pip3 install rpi\_ws281x — à lancer avec sudo (accès GPIO/DMA).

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

## Annexe F – Sécurité du CTF : honeypot et prise de contrôle

### F.1 – Le honeypot (défense : attraper les pirates)

Un honeypot (« pot de miel ») est un leurre : un service ou un hôte volontairement exposé, qui imite une cible intéressante — ici, un faux serveur de sapin — mais qui n’a aucune valeur réelle. Son seul but est d’attirer les attaquants et de détecter leurs tentatives. Comme aucun utilisateur légitime n’a de raison de s’y connecter, toute connexion devient suspecte et trahit un pirate.

Pour attraper une équipe adverse, déployez un faux serveur de sapin (par exemple sur un port voisin, ou en doublant votre vrai service) qui journalise chaque connexion : adresse IP source, port, horodatage et données reçues. Quelques pistes :

- Ouvrez une écoute (socket serveur, ou un outil comme nc en mode écoute) et enregistrez tout ce qui arrive.
- Lorsqu’une connexion arrive, relevez l’adresse IP source. Elle correspond au routeur du pôle Nord d’une équipe (172.31.0.N), ce qui identifie immédiatement l’équipe fautive.
- Faites répondre le honeypot pour occuper l’attaquant (fausses invites, lenteur) pendant que vous relevez la preuve dans vos journaux.

La preuve (l’adresse de l’attaquant dans vos journaux, avec l’horodatage) permet de réclamer les points : l’équipe prise perd 10 points et votre équipe les gagne.

### F.2 – Comprendre et prendre le contrôle du protocole adverse (attaque)

Pour prendre le contrôle du sapin d’une autre équipe, vous devez comprendre puis reproduire son protocole applicatif. La démarche habituelle, couche par couche :

- Découverte : balayez le réseau de la cible (nmap) pour trouver l’adresse de son serveur de sapin et le port ouvert choisi par l’équipe (rappel : ce port n’est pas réservé).
- Ouvrir la connexion : connectez-vous à ce port avec un client (nc, ou un script Python/JS sur un socket) et observez les échanges — la demande de mot de passe (couche session), puis le flux de données.
- Lire le flux encrypté : capturez le trafic (Wireshark / tshark) pour voir les segments TCP et leur contenu. Comme la couche présentation chiffre ou compresse les messages, le flux n’est pas lisible directement.
- Tenter de décrypter : analysez le flux pour deviner la méthode de la couche présentation (décalage de César, XOR, substitution, Vigenère, ou une compression). Testez des hypothèses (analyse de fréquence des caractères, décalages connus, mots probables comme « noel »), puis rejouez une commande valide chiffrée de la même façon pour piloter le sapin.

Rappel éthique et légal : ces techniques ne sont autorisées que contre les sapins des autres équipes, dans le cadre du concours et uniquement pendant la période prévue par l’enseignant. Balayer ou attaquer tout autre système est interdit.

## Annexe G – Filage du sapin (montage validé avec la bibliothèque sapin)

Cette annexe décrit le montage qui a été testé et validé le 1er décembre 2026 : Raspberry Pi 4 (Ubuntu), 240 DEL WS2812B réparties en deux sections chaînées (180 + 60), pilotées par la bibliothèque `sapin`. Contrairement à l’annexe E (rpi\_ws281x sur GPIO18), la bibliothèque sapin envoie les données par le bus SPI : le fil de données va donc sur la **broche physique 19 (GPIO10 – SPI0 MOSI)**, et aucun sudo n’est requis.

### G.1 – Schéma de branchement

![Schéma filage G](images/figure-4.png)

### G.2 – Broches GPIO utilisées sur le Raspberry Pi

| **Fonction** | **Broche physique** | **Nom GPIO** | **Raccord côté ruban** |
|---|---|---|---|
| Données | 19 | GPIO10 (SPI0 MOSI) | DIN de la 1re section (via résistance 330 Ω recommandée) |
| Masse | 6 (ou 9, 14, 20, 25, 30, 34, 39) | GND | GND du ruban ET GND de l’alimentation externe (masse commune) |
| 5 V (optionnel) | 2 ou 4 | 5V | +5V du ruban seulement pour un petit test (≈ 10 DEL max) |

**Attention :** la broche 12 (GPIO18) utilisée dans l’annexe E ne fonctionne pas avec la bibliothèque sapin. Repère : la broche 1 est dans le coin du connecteur, du côté du lecteur de carte microSD; les broches impaires sont sur la rangée intérieure.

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
- Limite de la bibliothèque : environ 444 DEL par trame (tampon SPI de 4096 octets, 9 octets par DEL).
- Sur un Pi 4, si les couleurs sont erratiques, fixer la fréquence du cœur : ajouter `core_freq_min=500` dans config.txt.
- Une seule application peut contrôler la guirlande à la fois; une deuxième instance échoue avec l’erreur 98.

### G.6 – Programme minimal (Python, bibliothèque sapin)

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
