from time import sleep
from sapin import Guirlande

guirlande = Guirlande(nombre_lumieres=240)   # 180 + 60 DEL
try:
    guirlande.tout_allumer(couleur=(255, 0, 0))   # tout en rouge
    sleep(1)
    guirlande.allumer(indice=0, couleur=(0, 255, 0))
    guirlande.jouer_sequence(etapes=[(i, (0, 0, 120), 20) for i in range(240)])
finally:
    guirlande.tout_eteindre()
