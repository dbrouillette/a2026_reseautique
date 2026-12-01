# Annexe C – Exemples de code (couche présentation)

Ces exemples sont fournis pour vous faire gagner du temps. La couche présentation est illustrée avec un chiffre de César (encryption) et un RLE (compression) sur la chaîne « les carottes sont cuites ». Adaptez-les à vos 5 méthodes d’encryption ou à vos 3 méthodes de compression.

### B.1 – Couche présentation en Python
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

### B.2 – Couche présentation en JavaScript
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

---

[← Retour à l'énoncé du projet final](../README.md)
