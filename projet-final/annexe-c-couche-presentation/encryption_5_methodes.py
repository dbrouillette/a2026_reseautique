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
