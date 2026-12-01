# Annexe A – Résumé du protocole (modèle OSI)

Votre équipe programme uniquement les couches 5, 6 et 7. Les couches 1 à 4 (sous la couche session) sont réalisées par défaut et gérées par l’équipement réseau en place et la pile TCP/IP du système.

| **Couche** | **Ce que le protocole doit faire** | **Réalisé par** |
|---|---|---|
| **7 – Application** | Interpréter les commandes reçues et les convertir en affichage sur le sapin ; gérer les codes (noel, arc, neige, on/off, couleur \[nom\]) ; refuser les commandes invalides et renvoyer l’état du sapin. | Équipe (à coder) |
| **6 – Présentation** | Chiffrer ou compresser les messages avant l’envoi : 2 méthodes d’encryption manuelle (parmi 5) OU 3 méthodes de compression. | Équipe (à coder) |
| **5 – Session** | Ouvrir la session avec un mot de passe sécurisé avant d’accepter des commandes ; maintenir la session de communication. | Équipe (à coder) |
| **4 – Transport** | Segment TCP sur le port choisi par l’équipe (non réservé, > 1023), connexion fiable entre le client et le serveur. | Par défaut (sockets / pile TCP du système) |
| **3 – Réseau** | Paquet IP, adressage et routage (IPv4 / IPv6) jusqu’au bon hôte. | Par défaut (système + routeurs) |
| **2 – Liaison** | Trame Ethernet, adresses MAC, commutation. | Par défaut (commutateurs Cisco 2960) |
| **1 – Physique** | Signal électrique sur le câble UTP Cat5e ; côté sapin, le Raspberry Pi pilote le ruban de DEL (voir l’annexe G, ou l’annexe E pour NeoPixel). | Par défaut (réseau) + matériel du sapin |

---

[← Retour à l'énoncé du projet final](../README.md)
