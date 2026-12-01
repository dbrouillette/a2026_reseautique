import socket

HOTE, PORT, MDP = "0.0.0.0", 4321, "noel2026"

def cesar(t, d):
    r = ""
    for c in t:
        b = ord('a') if c.islower() else ord('A')
        r += chr((ord(c) - b + d) % 26 + b) if c.isalpha() else c
    return r

s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
s.bind((HOTE, PORT)); s.listen(1)
print("Serveur du sapin en ecoute sur le port", PORT)

while True:
    conn, adr = s.accept()
    with conn:
        conn.sendall(b"Mot de passe : ")
        if conn.recv(1024).decode().strip() != MDP:
            conn.sendall(b"Acces refuse\n"); continue
        conn.sendall(b"Connecte. Envoyez une commande.\n")
        data = conn.recv(1024).decode().strip()
        commande = cesar(data, -3)     # couche presentation
        print("Commande recue :", commande)
        conn.sendall(f"Sapin : {commande} applique\n".encode())
