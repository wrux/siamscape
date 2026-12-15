"""Build the Bagan pottery court and pack sprites."""
from math import sin, cos, pi
from pathlib import Path
from PIL import Image, ImageDraw
from geometry import box, lathe, save, dark, wood, gold

jade, glaze, brick, clay = '136262','55bcb1','ad462a','e47d45'


def pit(full):
    for y,r,c in [(0,1.41,'926041'),(.12,1.25,'ad6039'),(.23,1.03,'653127')]:
        lathe(c,0,y,0,[(0,r),(.13,.91*r)],11)
    for i in range(11):
        a=i*2*pi/11
        lathe('cf8352' if i%3 else 'ac532f',1.04*cos(a),.28,1.04*sin(a),
              [(-.13,.32),(.09,.3),(.21,.16)],6)
    if full:
        for i in range(9):
            r=.55 if i<6 else .24
            x,z=r*cos(i*2*pi/6),r*sin(i*2*pi/6)
            y=.34 if i<6 else .71
            lathe('d86840',x,y,z,[(-.06,.38),(.25,.36),(.42,.19)],7)
            lathe('ffad69',x,y+.4,z,[(0,.21),(.055,.16)],7)
    save('red-clay' if full else 'clay-hollow')


def kiln():
    lathe(dark,0,0,0,[(0,1.47),(.25,1.44)])
    for i in range(9):
        r=1.38-.026*max(0,i-3)**2
        lathe('ba5431' if i%2 else 'da7043',0,.25+i*.235,0,
              [(0,r-.05),(.035,r),(.2,r),(.235,r-.05)],16)
    for y,r in [(.44,1.42),(1.57,1.32),(2.32,.76),(2.83,.58)]:
        lathe(dark,0,y,0,[(0,r),(.12,r)],16)
        lathe(gold,0,y+.05,0,[(0,r+.015),(.04,r+.015)],16)
    lathe(brick,0,2.34,0,[(0,.65),(.55,.48)],14)
    lathe('351813',0,2.95,0,[(0,.41),(.02,.41)],14)
    box('421b13',0,.73,1.31,1.24,.93,.22)
    for i in range(11):
        a=i*pi/10
        box('eb9854' if i!=5 else gold,.72*cos(a),.77+.6*sin(a),1.34,.31,.22,.33,a)
    for i in range(-3,4):
        h=.45+.25*sin(i*4+1)
        box('f34d12',i*.15,.36+h/2,1.45,.16,h,.1,.2*i)
        box('ffd34c',i*.15,.34+h/3,1.52,.13,h*.64,.05,.2*i)
    save('tablet-kiln')


def sun(x,y,z,r,lit):
    for i in range(12):
        a=i*pi/6
        box('fff19e' if lit else gold,x+r*.77*cos(a),y+r*.77*sin(a),z,
            r*.36,r*.115,.065,a)
    for i in range(8):
        box('ffca34' if lit else dark,x,y,z,r*.73,r*.73,.09,i*pi/16)
    box('fffbc2' if lit else clay,x,y,z+.06,r*.38,r*.38,.06,pi/4)


def desk():
    for x in [-1.23,1.23]:
        for z in [-.54,.54]:
            box(dark,x,.55,z,.19,1.1,.19)
            box(gold,x,.32,z,.23,.08,.23)
        box(wood,x,1.44,-.59,.14,1.34,.15)
    box(wood,0,.89,0,2.88,.32,1.35)
    for i in range(5):
        box('c88244',0,1.09,(i-2)*.32,3.12,.12,.305)
    box(jade,0,1.68,-.66,2.68,.98,.12)
    box(gold,0,2.2,-.65,2.94,.1,.29)
    for i in [-1,0,1]:
        box(glaze,i*.83,1.68,-.55,.74,.77,.07)
        sun(i*.83,1.68,-.48,.36,True)
        for n in range(3+i):
            box(clay,i*.88,1.2+n*.104,.16,.63,.1,.59)
    save('sun-desk')


def gate(lit):
    for i in range(3):
        box(brick if i==1 else clay,0,.11+i*.22,0,3.84-i*.3,.22,1.86-i*.21)
    for side in [-1,1]:
        x=1.29*side
        box(brick,x,1.74,0,.56,2.26,.82)
        for j in range(5):
            box('dc834d',x,.8+j*.46,0,.61,.11,.87)
        for y in [.8,2.61]:
            box(gold,x,y,0,.72,.14,.95)
        lathe(gold,x,3.,0,[(0,.28),(.26,.19),(.84,.035)])
    for i in range(6):
        box(jade if i%2 else gold,0,2.85+i*.17,0,3.69-.54*i,.18,1.18-i*.12)
    lathe(gold,0,3.83,0,[(0,.21),(.26,.15),(.61,.015)])
    box(dark,0,1.74,0,2.11,2.14,.36)
    for side in [-1,1]:
        box(glaze if lit else jade,0,1.74,side*.19,1.4,1.4,.13,pi/4)
        sun(0,1.74,side*.32,.94,lit)
        for i in range(5):
            box('fff493' if lit else '773721',(i-2)*.4,.79,side*.29,.28,.14,.25)
    save('sun-awake' if lit else 'sun-gate')


def sprites():
    out=Path(__file__).resolve().parents[1]/'assets/ui'
    for name in ['red-clay','blank-tablet','sun-tile']:
        im=Image.new('RGBA',(64,64))
        d=ImageDraw.Draw(im)
        ink='#2b1613'
        if name=='red-clay':
            for x,y in [(22,38),(43,39),(32,22)]:
                d.polygon([(x-17,y+6),(x-10,y-11),(x+4,y-15),(x+16,y-4),(x+17,y+12),(x-5,y+16)],'#bb5032',ink,width=3)
                d.polygon([(x-12,y+4),(x-8,y-8),(x+4,y-11),(x+10,y-6),(x,y+3)],'#ffac67')
        else:
            d.rounded_rectangle((5,7,59,59),7,'#974327',ink,width=3)
            d.rounded_rectangle((5,4,59,52),6,'#e69051',ink,width=3)
            d.rectangle((11,10,53,46),'#165558' if name=='sun-tile' else '#c06838','#ffca75',2)
            if name=='sun-tile':
                for i in range(12):
                    x,y=cos(i*pi/6),sin(i*pi/6)
                    d.line((32+x*12,28+y*12,32+x*16,28+y*16),'#ffda55',3)
                d.ellipse((23,19,41,37),'#ffb330','#fff587',2)
        im.save(out/(name+'.png'))


if __name__=='__main__':
    for active in [False,True]:
        pit(active)
        gate(active)
    kiln()
    desk()
    sprites()
