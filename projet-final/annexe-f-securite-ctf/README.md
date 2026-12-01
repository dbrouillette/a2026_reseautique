# Annexe F – Sécurité du CTF : honeypot et prise de contrôle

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

---

[← Retour à l'énoncé du projet final](../README.md)
