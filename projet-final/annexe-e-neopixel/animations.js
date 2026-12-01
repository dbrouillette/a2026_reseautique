const montrer = () => ws281x.render(pixels);
const remplir = (c) => { pixels.fill(c); montrer(); };
const rgb = (r, g, b) => (r << 16) | (g << 8) | b;

// 1) on / off
const on  = () => remplir(rgb(255,255,255));
const off = () => remplir(rgb(0,0,0));

// 2) couleur [nom] : couleur unie
const COULEURS = { rouge:rgb(255,0,0), vert:rgb(0,255,0), bleu:rgb(0,0,255),
                   jaune:rgb(255,255,0), blanc:rgb(255,255,255) };
const couleur = (nom) => remplir(COULEURS[nom] ?? rgb(255,255,255));

// 3) noel : alterner rouge et vert
function noel(repetitions = 10) {
  let n = 0;
  const id = setInterval(() => {
    for (let i = 0; i < NB_DEL; i++)
      pixels[i] = ((i + n) % 2 === 0) ? rgb(255,0,0) : rgb(0,255,0);
    montrer();
    if (++n >= repetitions) clearInterval(id);
  }, 500);
}

// 4) arc : arc-en-ciel défilant
function roue(pos) {
  if (pos < 85)  return rgb(pos*3, 255-pos*3, 0);
  if (pos < 170) { pos -= 85; return rgb(255-pos*3, 0, pos*3); }
  pos -= 170;    return rgb(0, pos*3, 255-pos*3);
}
function arc(cycles = 3) {
  let j = 0;
  const id = setInterval(() => {
    for (let i = 0; i < NB_DEL; i++)
      pixels[i] = roue((Math.floor(i*256/NB_DEL) + j) & 255);
    montrer();
    if (++j >= 256*cycles) clearInterval(id);
  }, 20);
}

// 5) neige : scintillement blanc
function neige() {
  setInterval(() => {
    pixels.fill(0);
    for (let k = 0; k < NB_DEL/5; k++)
      pixels[Math.floor(Math.random()*NB_DEL)] = rgb(255,255,255);
    montrer();
  }, 100);
}
