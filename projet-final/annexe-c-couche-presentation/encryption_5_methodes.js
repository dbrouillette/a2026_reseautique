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
