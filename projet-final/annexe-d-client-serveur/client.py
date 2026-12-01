import socket

def cesar(t, d):
    r = ""
    for c in t:
        b = ord('a') if c.islower() else ord('A')
        r += chr((ord(c) - b + d) % 26 + b) if c.isalpha() else c
    return r

s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
s.connect(("127.0.0.1", 4321))
print(s.recv(1024).decode(), end="")   # Mot de passe :
s.sendall(b"noel2026")
print(s.recv(1024).decode(), end="")   # Connecte...
s.sendall(cesar("noel", 3).encode())   # couche presentation
print(s.recv(1024).decode())
s.close()
