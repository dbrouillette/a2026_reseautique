# Annexe H – Gabarit de preuve technique (CTF)

Chaque capture ou détection par honeypot doit être accompagnée de ce rapport, remis à l’enseignant. Le gabarit à remplir est fourni en deux formats : [**gabarit-preuve-ctf.docx**](gabarit-preuve-ctf.docx) (Word) et [**gabarit-preuve-ctf.pdf**](gabarit-preuve-ctf.pdf) (PDF).

### H.1 – Identification

| **Champ** | **À inscrire** |
|---|---|
| Équipe déclarante (n°) | Votre numéro d’équipe |
| Membres | Noms des membres de l’équipe |
| Type de rapport | ☐ Capture (attaque)   ☐ Détection par honeypot (défense) |
| Équipe cible / adverse (n°) | Numéro de l’autre équipe |
| Adresse IP du sapin ciblé | ex. 10.N.100.20 |
| Port du service | Port du service attaqué |
| Date et heure de l’attaque | Horodatage |

### H.2 – Sections du rapport

| **Section** | **Contenu attendu** |
|---|---|
| 1. Résumé (TL;DR) | En une ou deux phrases : ce qui a été réalisé. |
| 2. Découverte / reconnaissance | Commandes utilisées (nmap, etc.) et résultats : hôte, port ouvert, service. |
| 3. Étapes de reproduction | Étape par étape, les commandes exactes permettant de refaire l’attaque (preuve de concept). |
| 4. Interception du flux | Capture Wireshark / tshark du flux chiffré. Joindre le fichier .pcapng et/ou des captures d’écran. |
| 5. Analyse de la couche présentation | Méthode identifiée (César, XOR, substitution, Vigenère, compression…) et raisonnement de décryptage. |
| 6. Jeton de l’enseignant | Le jeton secret déposé par l’enseignant sur le sapin, lu dans le flux déchiffré. |
| 7. Commande rejouée / effet obtenu | Preuve visible : sapin flashé en rouge à chaque seconde (capture d’écran ou vidéo horodatée). |
| 8. Détection par honeypot (défense) | Extrait de journal : IP source de l’attaquant (ex. 172.31.0.N), horodatage, port, données reçues, équipe identifiée. |
| 9. Pièces jointes | ☐ Fichiers .pcapng   ☐ Captures d’écran   ☐ Vidéo de la preuve   ☐ Journaux du honeypot |

### H.3 – Déclaration d’intégrité et validation

Le rapport se termine par une déclaration d’intégrité signée par l’équipe : le travail est celui de l’équipe, et aucun code source ni mot de passe n’a été reçu, acheté ou échangé avec une autre équipe. Un manquement est traité selon la politique d’intégrité académique du collège.

La dernière case est réservée à l’enseignant : validation (acceptée ou refusée), points attribués et points retirés à la cible.

---

[← Retour à l'énoncé du projet final](../README.md)
