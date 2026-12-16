# Annexe B – Plan d’adressage

N représente votre numéro d’équipe (de 1 à 20). Toutes les adresses dépendent de N : remplacez N par votre numéro partout dans le plan et dans les commandes.

Pour éviter les collisions entre les équipes, chaque équipe utilise le 3e octet .100 pour l’atelier du pôle Nord et .200 pour l’atelier du pôle Sud ; le numéro d’équipe N occupe le 2e octet.

Un seul routeur par équipe est branché sur le routeur inter-planétaire : le routeur du pôle Nord (Router0), situé dans l’atelier du pôle Nord. L’atelier du pôle Sud rejoint le routeur inter-planétaire en passant par le lien UTP interne, puis par le routeur du pôle Nord.

**Exemple pour l’équipe 3 :** 10.N.100.0 devient 10.3.100.0 ; 2001:DB8:ACAD:N2:: devient 2001:DB8:ACAD:32:: ; 172.31.0.N devient 172.31.0.3.

**Exemple pour l’équipe 12 (numéro à deux chiffres) :** 10.N.100.0 devient 10.12.100.0 ; 2001:DB8:ACAD:N2:: devient 2001:DB8:ACAD:122:: ; 172.31.0.N devient 172.31.0.12.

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

### Récapitulatif des réseaux par équipe (1 à 20)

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
| 10 | 10.10.100.0 /24 | 10.10.200.0 /24 | 2001:DB8:ACAD:102::/64 | 10.10.0.0 /30 | 172.31.0.10 |
| 11 | 10.11.100.0 /24 | 10.11.200.0 /24 | 2001:DB8:ACAD:112::/64 | 10.11.0.0 /30 | 172.31.0.11 |
| 12 | 10.12.100.0 /24 | 10.12.200.0 /24 | 2001:DB8:ACAD:122::/64 | 10.12.0.0 /30 | 172.31.0.12 |
| 13 | 10.13.100.0 /24 | 10.13.200.0 /24 | 2001:DB8:ACAD:132::/64 | 10.13.0.0 /30 | 172.31.0.13 |
| 14 | 10.14.100.0 /24 | 10.14.200.0 /24 | 2001:DB8:ACAD:142::/64 | 10.14.0.0 /30 | 172.31.0.14 |
| 15 | 10.15.100.0 /24 | 10.15.200.0 /24 | 2001:DB8:ACAD:152::/64 | 10.15.0.0 /30 | 172.31.0.15 |
| 16 | 10.16.100.0 /24 | 10.16.200.0 /24 | 2001:DB8:ACAD:162::/64 | 10.16.0.0 /30 | 172.31.0.16 |
| 17 | 10.17.100.0 /24 | 10.17.200.0 /24 | 2001:DB8:ACAD:172::/64 | 10.17.0.0 /30 | 172.31.0.17 |
| 18 | 10.18.100.0 /24 | 10.18.200.0 /24 | 2001:DB8:ACAD:182::/64 | 10.18.0.0 /30 | 172.31.0.18 |
| 19 | 10.19.100.0 /24 | 10.19.200.0 /24 | 2001:DB8:ACAD:192::/64 | 10.19.0.0 /30 | 172.31.0.19 |
| 20 | 10.20.100.0 /24 | 10.20.200.0 /24 | 2001:DB8:ACAD:202::/64 | 10.20.0.0 /30 | 172.31.0.20 |

### Le routeur inter-planétaire (Avaya ERS 4850)

Le commutateur Avaya 4850 est un commutateur de couche 3 (Ethernet Routing Switch). Il sert de routeur inter-planétaire : chaque équipe y branche un seul routeur (son routeur du pôle Nord, Router0) et y pointe la route 10.0.0.0/8. Le routage entre les équipes se fait en IPv4, uniquement avec des routes statiques.

Le routeur inter-planétaire connaît chaque équipe grâce aux routes statiques /24 ci-dessous. De son côté, le routeur du pôle Nord de chaque équipe achèmine tout le réseau 10.0.0.0/8 vers le routeur inter-planétaire (voir « Côté de chaque équipe » plus bas).

#### Configuration du 4850 (CLI Avaya)

À titre informatif, voici la configuration du routeur inter-planétaire (Avaya ERS 4850).

```
enable
configure terminal
ip routing
vlan create 100 type port
vlan members add 100 1-20
interface vlan 100
 ip address 172.31.0.254 255.255.255.0
 exit
```

#### Routes statiques (une paire par équipe)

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
ip route 10.10.100.0 255.255.255.0 172.31.0.10 1
ip route 10.10.200.0 255.255.255.0 172.31.0.10 1
ip route 10.11.100.0 255.255.255.0 172.31.0.11 1
ip route 10.11.200.0 255.255.255.0 172.31.0.11 1
ip route 10.12.100.0 255.255.255.0 172.31.0.12 1
ip route 10.12.200.0 255.255.255.0 172.31.0.12 1
ip route 10.13.100.0 255.255.255.0 172.31.0.13 1
ip route 10.13.200.0 255.255.255.0 172.31.0.13 1
ip route 10.14.100.0 255.255.255.0 172.31.0.14 1
ip route 10.14.200.0 255.255.255.0 172.31.0.14 1
ip route 10.15.100.0 255.255.255.0 172.31.0.15 1
ip route 10.15.200.0 255.255.255.0 172.31.0.15 1
ip route 10.16.100.0 255.255.255.0 172.31.0.16 1
ip route 10.16.200.0 255.255.255.0 172.31.0.16 1
ip route 10.17.100.0 255.255.255.0 172.31.0.17 1
ip route 10.17.200.0 255.255.255.0 172.31.0.17 1
ip route 10.18.100.0 255.255.255.0 172.31.0.18 1
ip route 10.18.200.0 255.255.255.0 172.31.0.18 1
ip route 10.19.100.0 255.255.255.0 172.31.0.19 1
ip route 10.19.200.0 255.255.255.0 172.31.0.19 1
ip route 10.20.100.0 255.255.255.0 172.31.0.20 1
ip route 10.20.200.0 255.255.255.0 172.31.0.20 1
```

#### Côté de chaque équipe (routeurs Cisco de bordure)

Le routeur du pôle Nord (Router0) achèmine tout le réseau 10.0.0.0/8 vers le routeur inter-planétaire (172.31.0.254) ; l’adresse exacte du lien est fournie par l’enseignant.

```
! Router0 = routeur du pôle Nord (seul branché au routeur inter-planétaire)
ip route 10.0.0.0 255.0.0.0 172.31.0.254    ! vers les autres équipes
ip route 10.N.200.0 255.255.255.0 10.N.0.2  ! vers le réseau du pôle Sud
! Router1 = routeur du pôle Sud (tout par défaut vers le pôle Nord)
ip route 0.0.0.0 0.0.0.0 10.N.0.1
```

#### Service DHCP / DNS (atelier du pôle Nord)

Le serveur DHCP distribue aux postes de l’atelier du pôle Nord : plage 10.N.100.100 à 10.N.100.110, masque /24, passerelle 10.N.100.1, serveur DNS 10.N.100.30. Le serveur DNS résout les noms de l’atelier (site web, sapin) vers les adresses 10.N.100.x.

#### Remarque IPv4 / IPv6

Le plan entre équipes est en IPv4 : le 4850 fait du routage statique IPv4 simple, et le sapin comme les serveurs visés par les autres équipes (CTF) sont sur le réseau IPv4 du pôle Nord. L’atelier du pôle Sud est en double pile (IPv4 + IPv6) : l’IPv6 sert à l’interne de l’atelier, et l’IPv4 (.200) lui permet de joindre les autres équipes à travers le routeur inter-planétaire.

---

[← Retour à l'énoncé du projet final](../README.md)
