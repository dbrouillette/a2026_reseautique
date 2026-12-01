# Annexe D – Exemple de client / serveur

Serveur et client minimaux. Le port 4321 est utilisé ici à titre d’exemple : votre équipe choisit son propre port (non réservé). Le serveur demande un mot de passe (couche session), déchiffre le message (couche présentation) puis interprète la commande (couche application). Les sockets correspondent à la couche transport.

### D.1 – Serveur en Python
Fichier : [`serveur.py`](serveur.py)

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

### D.2 – Client en Python
Fichier : [`client.py`](client.py)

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

### D.3 – Serveur en JavaScript (Node.js)
Fichier : [`serveur.js`](serveur.js)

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

### D.4 – Client en JavaScript (Node.js)
Fichier : [`client.js`](client.js)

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

---

[← Retour à l'énoncé du projet final](../README.md)
