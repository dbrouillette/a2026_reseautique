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
