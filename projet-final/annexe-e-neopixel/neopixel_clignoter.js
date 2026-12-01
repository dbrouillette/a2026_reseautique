const ws281x = require('rpi-ws281x');

const NB_DEL = 30;
ws281x.configure({ leds: NB_DEL, gpio: 18, brightness: 128 });
const pixels = new Uint32Array(NB_DEL);

pixels.fill(0xff0000);        // tout allumer en rouge (0xRRGGBB)
ws281x.render(pixels);

// Clignoter en rouge chaque seconde (preuve de capture CTF)
let allume = true;
setInterval(() => {
  pixels.fill(allume ? 0xff0000 : 0x000000);
  ws281x.render(pixels);
  allume = !allume;
}, 500);
