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
