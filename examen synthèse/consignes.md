![Bannière de l'examen synthèse, dans un style WordArt volontairement kitsch](images/banniere-examen.svg)

# Examen synthèse – Consignes

**420-313-RI – Réseautique (Automne 2026)**

| | |
| --- | --- |
| **Date** | Lundi 14 décembre 2026 |
| **Heure** | 16 h à 19 h |
| **Local** | Groupe 00001 : **SB0134** · Groupe 00002 : **SB0110** |
| **Durée** | 3 heures |
| **Pondération** | **40 %** de la note finale |
| **Mode** | En présentiel, au local de ton groupe |
| **Matière** | Chapitres **1 à 17** du cours CCNA1, **sauf les chapitres 2, 10 et 16** |
| **Plateforme** | Moodle (partie théorique) et Packet Tracer (partie pratique) |

## 1. Déroulement

L'examen comporte **deux parties**, faites pendant la même séance.

| Partie | Où | Remise | Pondération |
| --- | --- | --- | --- |
| **1. Théorique** | Questionnaire Moodle | Envoyé dans Moodle avant la fin du temps | 68 points, **16 %** de la note finale |
| **2. Pratique** | Packet Tracer | Fichier `.pkt` déposé dans Moodle | 40 points, **24 %** de la note finale |

> ⏰ Les 3 heures couvrent **les deux parties** : à toi de répartir ton temps. La partie pratique vaut **plus** que la théorie (24 % contre 16 %) : garde-lui au moins la moitié du temps.

> 🔐 **C'est ta responsabilité** de t'assurer, **avant l'examen**, que tu es capable de te connecter à **Cisco Netacad** (pour ouvrir Packet Tracer) et à **Moodle**. **Aucun temps supplémentaire** ne sera accordé pendant l'examen pour régler un problème de connexion.

## 2. Ce qui est permis ✅

- **L'ordinateur du local**, où Packet Tracer est déjà installé. Les ordinateurs personnels ne sont pas permis.
- Moodle, **seulement** pour faire le questionnaire et déposer ton fichier, et Cisco Netacad, **seulement** pour ouvrir Packet Tracer.
- Tes **laboratoires imprimés**, annotés à la main.
- Ton **rapport du projet final**, imprimé.
- Jusqu'à **5 feuilles de notes manuscrites**, recto verso, de format lettre (8 ½ × 11 po).

## 3. Ce qui est interdit ❌

- **Toute intelligence artificielle générative** (ChatGPT, Gemini, Claude, Copilot, etc.) : **note de zéro**.
- Internet, sauf Moodle et la connexion à Cisco Netacad nécessaire pour ouvrir Packet Tracer.
- Ton ordinateur personnel : tu utilises seulement l'ordinateur du local.
- Le cellulaire, la montre intelligente et tout autre appareil électronique.
- Toute communication avec une autre personne pendant l'examen.
- Les cartons aide-mémoire (genre « cartons Dollarama ») : **pas permis cette fois**, seulement les feuilles de format lettre.
- Les notes tapées à l'ordinateur puis imprimées : les 5 feuilles de notes doivent être **écrites à la main**.

> 📱 **En arrivant**, dépose ton cellulaire (éteint ou en mode silencieux) sur la **table prévue à l'avant de la classe**. Tu le récupères en sortant.

> ⚠️ Aucun retard n'est permis, et un travail non remis dans les délais vaut **0**.

## 4. Partie 1 – Théorique (Moodle)

Le questionnaire Moodle peut contenir les types de questions suivants :

- choix multiples (une ou plusieurs bonnes réponses);
- associations (par exemple, associer une adresse IP à son type);
- réponses courtes et phrases à trous;
- questions à développement (justifier, comparer, donner un exemple).

> 📌 Certaines questions sont **pigées dans le test de révision CCNA1** du cours sur Moodle. C'est la meilleure façon de te préparer : refais-le autant de fois que tu veux.

### Matière à réviser

> 📚 L'examen porte sur les **chapitres 1 à 17** du cours CCNA1 (Cisco Netacad), **en excluant les chapitres 2, 10 et 16**. Concrètement : les chapitres 1, 3 à 9, 11 à 15 et 17.

- **Modèles OSI et TCP/IP** : les couches, leur rôle, la correspondance entre les deux modèles.
- **Protocoles** : IP, TCP vs UDP, ARP, DNS, ICMP, DHCP, HTTP, FTP; à quelle couche ils travaillent et comment ils interagissent.
- **Adressage IPv4** : adresses privées, publiques, de bouclage et expérimentales; passerelle par défaut.
- **Sous-réseaux** : choisir le bon masque selon le nombre d'hôtes, découper une plage d'adresses.
- **Commandes de diagnostic** : `ipconfig`, `ping`, `tracert`, `nslookup`, `netstat`.
- **Cisco IOS** : les modes (utilisateur, privilégié, configuration globale) et les messages d'erreur courants.
- **Médias** : câble UTP, paires torsadées et diaphonie, fibre optique.
- **Architectures** : client/serveur vs poste à poste (peer-to-peer).
- **Caractéristiques d'un réseau** : latence, tolérance aux pannes, évolutivité, qualité de service.

## 5. Partie 2 – Pratique (Packet Tracer)

Tu reçois un mandat : relier les réseaux d'une entreprise et **prouver dans Packet Tracer que tout fonctionne**. Attends-toi à devoir :

- bâtir la topologie avec les routeurs et commutateurs demandés;
- **découper une plage d'adresses** en sous-réseaux et documenter ton plan d'adressage;
- configurer des postes en **adressage statique** et d'autres en **adressage automatique (DHCP)**;
- configurer les interfaces des routeurs et le **routage statique**;
- configurer un **serveur web** et un **nom de domaine (DNS)** qui pointe vers ce serveur;
- **tester** : `ping` entre les réseaux, accès au site web par son adresse IP **et** par son nom.

### Ce qui est évalué

| Critère | Ce qu'on vérifie |
| --- | --- |
| Topologie | Les bons appareils, bien branchés |
| Plan d'adressage | Sous-réseaux cohérents et sans chevauchement |
| Postes | Adressage statique et DHCP fonctionnels |
| Routeurs | Interfaces configurées et routes statiques correctes |
| Services | Serveur web et DNS fonctionnels |
| Tests de connectivité | Chaque réseau joint les autres et le serveur web, par IP et par nom |

> 💡 Un réseau qui **fonctionne** vaut beaucoup de points : teste au fur et à mesure (`ping` après chaque étape) plutôt que tout à la fin.

### Remise

1. Enregistre ton fichier sous le nom `Nom_Prenom_examen.pkt`.
2. Dépose-le dans la remise Moodle de l'examen **avant la fin du temps**.
3. Vérifie que le dépôt est bien terminé (le fichier apparaît dans la remise).

> ⚠️ Enregistre souvent (`Ctrl+S`) : Packet Tracer peut planter.

## 6. Pour te préparer

- [ ] Imprimer tes **laboratoires** et ton **projet final**, et les annoter à la main.
- [ ] Préparer tes **5 feuilles de notes manuscrites** (recto verso, format lettre) : commandes, découpage en sous-réseaux, protocoles et couches.
- [ ] Refaire le **test de révision CCNA1** sur Moodle jusqu'à le réussir sans hésiter.
- [ ] Revoir ton **plan d'adressage du projet final** et refaire un découpage en sous-réseaux sans aide.
- [ ] Refaire un réseau à deux routeurs dans Packet Tracer : interfaces, routes statiques, DHCP, DNS et serveur web.
- [ ] Réviser les commandes Cisco de base :

```text
enable
configure terminal
interface g0/0/0
 ip address 192.168.1.1 255.255.255.0
 no shutdown
exit
ip route <réseau> <masque> <prochain saut>
ip dhcp excluded-address <première> <dernière>
ip dhcp pool <nom>
 network <réseau> <masque>
 default-router <passerelle>
 dns-server <serveur>
```

- [ ] Vérifier que tu peux te connecter à **Cisco Netacad** et à **Moodle**, et connaître tes **identifiants du cégep** pour ouvrir une session sur l'ordinateur du local. Le cellulaire sera à l'avant : pas de double authentification de dernière minute! Aucun temps supplémentaire ne sera accordé pour un problème de connexion.

**Bonne chance!** 🍀
