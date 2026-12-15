"""Rebuild Sipsongbana's tea garden, brass kettle and inventory icons."""
from math import sin, cos, pi
from pathlib import Path
from geometry import box, face, lathe, save, dark, wood, gold
from PIL import Image, ImageDraw


def shoot(x, y, z, angle, length, rise, shades):
    # Two faces folded about the midrib, tapering into a pointed tip.
    def point(t, side):
        w = side * sin(t*pi) * length * .32
        return (x + t*length*cos(angle) - w*sin(angle),
                y + rise*t + .09*sin(pi*t) - abs(w)*.4,
                z + t*length*sin(angle) + w*cos(angle))
    for side, color in zip([-1,1], shades):
        for i in range(3):
            a, b = i/3, (i+1)/3
            facet = [point(a,0),point(b,0),point(b,side),point(a,side)]
            face(color,*facet)
            face(color,*reversed(facet))


def bush(fresh):
    box('492e21',0,.2,0,2.7,.4,1.7)
    for side in [-1,1]:
        for i in range(3):
            box('ae6636',0,.09+.15*i,side*.89,2.87,.14,.12)
            box('a25631',side*1.39,.09+.15*i,0,.12,.14,1.7)
        for j in range(-2,3):
            box(dark,j*.66,.28,side*.97,.09,.58,.07)
            box(gold,j*.66,.42,side*.973,.1,.06,.08)
    for i in range(6):
        x, z = (i%3-1)*.86, (i//3-.5)*.82
        y = 1.16 + .12*sin(i*5.)
        lathe('4c702d',x,y,z,[(-.76,.18),(-.39,.47),(-.11,.56),(.14,.33),(.22,.1)],8)
        for j in range(20):
            palette = [('29542b','497c31'),('416e29','669536'),('568730','82aa42')][j//7]
            shoot(x,y-.38+j*.03,z,2.4*j+i,.68-.012*j,.18+.15*sin(j),palette)
        if fresh:
            lathe('b7bd42',x,y+.14,z,[(0,.035),(.49,.017)],6)
            for j in range(5):
                shoot(x,y+.19+j*.069,z,i+j*2.39,.51-.066*j,.32,
                      ('95bf2f','e4e97a') if j<4 else ('efc337','fff3a6'))
    save('tea-bush' if fresh else 'tea-picked')


def stove():
    # A brick brazier with a firebox, curved brass spout and rattan bail.
    for i in range(5):
        lathe('94442a' if i%2 else 'bc6136',0,i*.204,0,[(0,.82),(.2,.83)],14)
    for y in [.08,.89,1.03]:
        lathe(dark,0,y,0,[(0,.87),(.075,.87)],14)
    box('351b18',0,.53,.825,.75,.58,.085)
    for i in range(-2,3):
        box('f57b20',i*.13,.46,.88,.11,.28-.06*abs(i),.046,.18*i)
        box('ffc344',i*.13,.39,.908,.08,.13,.03)
    lathe('cf8032',0,1.10,0,[(0,.54),(.11,.74),(.46,.83),(.74,.61),(.81,.43)],18)
    for y,r in [(1.23,.76),(1.52,.84),(1.63,.79),(1.93,.51)]:
        lathe('ffcb63',0,y,0,[(0,r),(.048,r)],18)
    lathe('396660',0,1.99,0,[(0,.47),(.11,.33),(.17,.09)],18)
    lathe(gold,0,2.15,0,[(0,.08),(.1,.15),(.17,.06)])
    for i in range(15):
        t = i/14
        x,y = .61+.73*t,1.39+.63*t*t
        r = .19-.082*t
        lathe('d99943',x,y,0,[(-.09,r),(.09,r)],10)
    lathe('ffe078',x,y+.09,0,[(0,.155),(.07,.15)])
    lathe('593320',x,y+.16,0,[(0,.1),(.012,.1)])
    for i in range(15):
        a = (i+.5)*pi/15
        box('794126' if i<5 or i>9 else 'e6a855',.69*cos(a),1.7+1.02*sin(a),0,
            .14,.25,.14,a)
    for x in [-1.13,1.13]:
        box(wood,x,.47,.49,.59,.94,.75)
        box('d39451',x,.96,.49,.68,.095,.79)
        lathe('5cb3aa',x,1.02,.59,[(0,.125),(.07,.14),(.3,.27)])
        lathe('fff2c0',x,1.31,.59,[(0,.28),(.045,.27)])
        lathe('aa5d1b',x,1.356,.59,[(0,.226),(.006,.226)])
    save('tea-stove')


def icons():
    out = Path(__file__).resolve().parents[1]/'assets/ui'
    ink = '#251b18'
    for tea in [False,True]:
        im = Image.new('RGBA',(64,64))
        d = ImageDraw.Draw(im)
        if tea:
            for x in [22,34,46]:
                d.line([(x,16),(x-3,10),(x,4)],'#fff4ce',3)
            d.ellipse((5,45,59,60),'#519e96',ink,width=3)
            d.polygon([(6,28),(58,28),(46,51),(18,51)],'#82ded1',ink,width=3)
            d.ellipse((4,17,60,37),'#fff0c1',ink,width=3)
            d.ellipse((10,23,54,34),'#b56621',ink,width=2)
            d.arc((15,22,49,32),18,148,'#ffca51',3)
            d.line([(19,39),(24,46)],'#ddffed',4)
        else:
            d.line([(13,60),(39,23)],ink,7)
            d.line([(13,60),(39,23)],'#b5d357',3)
            for x,y,u,v,w,h in [(23,46,8,9,-12,5),(29,40,59,25,5,10),(32,31,46,3,-10,-3)]:
                m,n = (x+u)//2,(y+v)//2
                d.polygon([(x,y),(m+w,n+h),(u,v),(m-w,n-h)],'#92cf44',ink,width=3)
                d.line([(x,y),(m,n)],'#376b25',3)
        im.save(out/('river-tea.png' if tea else 'tea-tips.png'))


if __name__ == '__main__':
    bush(True)
    bush(False)
    stove()
    icons()
