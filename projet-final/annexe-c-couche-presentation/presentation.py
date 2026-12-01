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
