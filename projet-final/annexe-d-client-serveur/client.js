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
