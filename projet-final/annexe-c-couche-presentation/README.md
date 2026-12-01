# Annexe C – Exemples de code (couche présentation)

Ces exemples sont fournis pour vous faire gagner du temps. La couche présentation est illustrée avec un chiffre de César (encryption) et un RLE (compression) sur la chaîne « les carottes sont cuites ». Adaptez-les à vos 2 méthodes d’encryption ou à vos 3 méthodes de compression.

### C.1 – Couche présentation en Python
Fichier : [`presentation.py`](presentation.py)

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

### C.2 – Couche présentation en JavaScript
Fichier : [`presentation.js`](presentation.js)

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

### C.3 – Les 5 méthodes d’encryption manuelle en Python
Chaque méthode a sa fonction d’encryption et sa fonction inverse. Votre équipe en choisit 2. Le programme affiche le message chiffré, puis le message déchiffré.

Fichier : [`encryption_5_methodes.py`](encryption_5_methodes.py)

```python
message = "les carottes sont cuites"
ALPHABET = "abcdefghijklmnopqrstuvwxyz"

# 1) Décalage de César : chaque lettre avance de d positions
def cesar(texte, d):
    r = ""
    for c in texte:
        if c in ALPHABET:
            r += ALPHABET[(ALPHABET.index(c) + d) % 26]
        else:
            r += c
    return r

# 2) Substitution : chaque lettre est remplacée selon un alphabet mélangé (la clé)
CLE_SUB = "qwertyuiopasdfghjklzxcvbnm"
def substitution(texte, cle=CLE_SUB):
    return "".join(cle[ALPHABET.index(c)] if c in ALPHABET else c for c in texte)
def substitution_inverse(texte, cle=CLE_SUB):
    return "".join(ALPHABET[cle.index(c)] if c in cle else c for c in texte)

# 3) Vigenère : César dont le décalage change à chaque lettre selon un mot-clé
def vigenere(texte, cle, sens=1):
    r, k = "", 0
    for c in texte:
        if c in ALPHABET:
            d = ALPHABET.index(cle[k % len(cle)]) * sens
            r += ALPHABET[(ALPHABET.index(c) + d) % 26]
            k += 1
        else:
            r += c
    return r

# 4) Transposition par colonnes : on écrit en lignes de n caractères, on lit par colonnes
def transposition(texte, n):
    texte += "_" * (-len(texte) % n)              # compléter la dernière ligne
    return "".join(texte[i::n] for i in range(n))
def transposition_inverse(texte, n):
    lignes = len(texte) // n                      # nombre de lignes du tableau
    if lignes == 0:
        return texte
    return transposition(texte, lignes).rstrip("_")

# 5) XOR : chaque octet est combiné à la clé ; le résultat est envoyé en hexadécimal
def xor(texte, cle):
    octets = texte.encode()
    return bytes(o ^ ord(cle[i % len(cle)]) for i, o in enumerate(octets)).hex()
def xor_inverse(hexa, cle):
    octets = bytes.fromhex(hexa)
    return bytes(o ^ ord(cle[i % len(cle)]) for i, o in enumerate(octets)).decode()

print("César        :", cesar(message, 3), "->", cesar(cesar(message, 3), -3))
print("Substitution :", substitution(message), "->", substitution_inverse(substitution(message)))
print("Vigenère     :", vigenere(message, "noel"), "->", vigenere(vigenere(message, "noel"), "noel", -1))
print("Transposition:", transposition(message, 4), "->", transposition_inverse(transposition(message, 4), 4))
print("XOR          :", xor(message, "sapin"), "->", xor_inverse(xor(message, "sapin"), "sapin"))
```

### C.4 – Les 5 méthodes d’encryption manuelle en JavaScript (Node.js)
Mêmes méthodes et mêmes résultats qu’en Python. Lancez le programme avec : node encryption\_5\_methodes.js

Fichier : [`encryption_5_methodes.js`](encryption_5_methodes.js)

```
var message = "les carottes sont cuites";
var ALPHABET = "abcdefghijklmnopqrstuvwxyz";

// 1) Décalage de César : chaque lettre avance de d positions
function cesar(texte, d) {
  var r = "";
  for (var i = 0; i < texte.length; i++) {
    var p = ALPHABET.indexOf(texte.charAt(i));
    r += p < 0 ? texte.charAt(i) : ALPHABET.charAt(((p + d) % 26 + 26) % 26);
  }
  return r;
}

// 2) Substitution : chaque lettre est remplacée selon un alphabet mélangé (la clé)
var CLE_SUB = "qwertyuiopasdfghjklzxcvbnm";
function substitution(texte, cle, source) {
  cle = cle || CLE_SUB; source = source || ALPHABET;
  var r = "";
  for (var i = 0; i < texte.length; i++) {
    var p = source.indexOf(texte.charAt(i));
    r += p < 0 ? texte.charAt(i) : cle.charAt(p);
  }
  return r;
}
function substitutionInverse(texte, cle) {
  return substitution(texte, ALPHABET, cle || CLE_SUB);
}

// 3) Vigenère : César dont le décalage change à chaque lettre selon un mot-clé
function vigenere(texte, cle, sens) {
  sens = sens || 1;
  var r = "", k = 0;
  for (var i = 0; i < texte.length; i++) {
    var p = ALPHABET.indexOf(texte.charAt(i));
    if (p < 0) { r += texte.charAt(i); continue; }
    var d = ALPHABET.indexOf(cle.charAt(k % cle.length)) * sens;
    r += ALPHABET.charAt(((p + d) % 26 + 26) % 26);
    k++;
  }
  return r;
}

// 4) Transposition par colonnes : on écrit en lignes de n caractères, on lit par colonnes
function transposition(texte, n) {
  while (texte.length % n !== 0) texte += "_";   // compléter la dernière ligne
  var r = "";
  for (var col = 0; col < n; col++)
    for (var i = col; i < texte.length; i += n) r += texte.charAt(i);
  return r;
}
function transpositionInverse(texte, n) {
  var lignes = Math.floor(texte.length / n);     // nombre de lignes du tableau
  if (lignes === 0) return texte;
  return transposition(texte, lignes).replace(/_+$/, "");
}

// 5) XOR : chaque caractère est combiné à la clé ; le résultat est envoyé en hexadécimal
function xor(texte, cle) {
  var hexa = "";
  for (var i = 0; i < texte.length; i++) {
    var o = texte.charCodeAt(i) ^ cle.charCodeAt(i % cle.length);
    hexa += (o < 16 ? "0" : "") + o.toString(16);
  }
  return hexa;
}
function xorInverse(hexa, cle) {
  var r = "";
  for (var i = 0; i < hexa.length; i += 2) {
    var o = parseInt(hexa.substr(i, 2), 16) ^ cle.charCodeAt((i / 2) % cle.length);
    r += String.fromCharCode(o);
  }
  return r;
}

console.log("César        : " + cesar(message, 3) + " -> " + cesar(cesar(message, 3), -3));
console.log("Substitution : " + substitution(message) + " -> " + substitutionInverse(substitution(message)));
console.log("Vigenère     : " + vigenere(message, "noel") + " -> " + vigenere(vigenere(message, "noel"), "noel", -1));
console.log("Transposition: " + transposition(message, 4) + " -> " + transpositionInverse(transposition(message, 4), 4));
console.log("XOR          : " + xor(message, "sapin") + " -> " + xorInverse(xor(message, "sapin"), "sapin"));
```

---

[← Retour à l'énoncé du projet final](../README.md)
