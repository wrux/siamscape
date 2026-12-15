"""Build jade silk festival cuffs and their inventory and style icons."""
from math import pi, sin, cos
from PIL import Image, ImageDraw
from geometry import OUT, lathe, save, gold
from characters import oval


def cuffs():
    for i, color in enumerate([gold, '177169', '38c6aa', '126566', gold]):
        lathe(color, 0, -.25 + i*.032, .038 - i*.005,
              [(0,.098+i*.002),(.029,.101+i*.002)], 16)
    for i in range(8):
        a = i*pi/4
        x,z = .109*sin(a),.028+.109*cos(a)
        oval('ffda72',x,-.172,z,.022,.037,.022,8)
        oval('bd3852',1.12*x,-.172,.028+1.12*(z-.028),.015,.019,.015,8)
    save('festival-bands')


def icon(name):
    im = Image.new('RGBA',(64,64))
    d = ImageDraw.Draw(im)
    ink, light = '#271a21','#ffe995'
    if name == 'festival-bands':
        for x,y in [(3,4),(22,21)]:
            for off,c in [(0,'#ffbd4d'),(5,'#116560'),(10,'#31bfa0'),(15,'#19786f'),(20,'#ffbd4d')]:
                d.ellipse((x,y+off,x+37,y+off+17),fill=c,outline=ink,width=2)
            d.ellipse((x+6,y+24,x+31,y+32),fill='#362135',outline=light)
            d.polygon([(x+19,y+1),(x+27,y+11),(x+19,y+22),(x+11,y+11)],fill=light,outline=ink)
            d.ellipse((x+15,y+7,x+23,y+15),fill='#c3224c',outline=ink)
    else:
        if name == 'ring-cover':
            d.polygon([(32,2),(56,11),(53,41),(32,61),(11,41),(8,11)],fill='#176968',outline=ink,width=3)
            d.polygon([(32,7),(50,14),(47,38),(32,53)],fill='#39baab')
        else:
            for y in [35,43,51]:
                d.line((4,y+6,30,y-5),fill=ink,width=6)
                d.line((4,y+6,30,y-5),fill='#64e5d7',width=3)
        for w,c in [(10,ink),(6,'#ee9635'),(3,light)]:
            d.ellipse((4,15,60,45),outline=c,width=w)
        d.polygon([(44,4),(47,14),(57,17),(47,20),(44,30),(41,20),(31,17),(41,14)],fill='#fff6b7')
    im.save(OUT.parent/'ui'/(name+'.png'))


if __name__ == '__main__':
    cuffs()
    for name in ['festival-bands','ring-cover','ring-glide']:
        icon(name)
