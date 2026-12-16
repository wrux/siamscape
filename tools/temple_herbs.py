"""Generate Wat Saphan's harvestable planters, pestle and inventory sprites."""
from math import cos, sin, pi
from pathlib import Path
from PIL import Image, ImageDraw
from geometry import lathe, face, save, gold, dark, wood

UI = Path(__file__).resolve().parents[1] / 'assets/ui'
COLORS = dict(ginger='e79646', lemongrass='c3d453', indigo='6288ed', camphor='58d3bb',
              lotus='f780a0', jasmine='f5da97', moon='bc93f8')


def leaf(origin, angle, reach, height, width, tint):
    # A folded blade with a raised spine and a drooping point.
    x, y, z = origin
    def point(t, edge):
        w = width * sin(pi*t) * edge
        return (x+cos(angle)*reach*t-sin(angle)*w,
                y+height*t+.22*sin(pi*t)-abs(w)*.42,
                z+sin(angle)*reach*t+cos(angle)*w)
    for side, color in [(-1, tint), (1, '498447')]:
        for j in range(4):
            a, b = j/4, (j+1)/4
            points = [point(a, 0), point(b, 0), point(b, side), point(a, side)]
            face(color, *points)
            face(color, *reversed(points))


def planter(key=None):
    lathe('226261', 0, 0, 0, [(0,.42),(.18,.48),(.47,.67),(.76,.58),(.86,.64)], 14)
    for h, r in [(.09,.49),(.43,.673),(.69,.62),(.83,.665)]:
        lathe(gold, 0, h, 0, [(0,r),(.046,r)], 14)
    lathe('478b83' if key == 'lotus' else dark, 0, .87, 0, [(0,.59),(.02,.59)], 14)
    for i in range(9):
        a = i*2.4
        leaf((0,.89,0), a, .51, .04, .11, '86b446')
    if not key:
        save('herb-picked')
        return
    color = COLORS[key]
    if key == 'lemongrass':
        for i in range(35):
            a = i*2.4
            leaf((.21*cos(a),.88,.21*sin(a)), a, .19+.45*(i%7)/6,
                 1.26-.77*(i%7)/6, .042, color)
    elif key in ('ginger', 'camphor', 'indigo'):
        for i in range(6):
            a = i*2.4
            x, z = .31*cos(a), .31*sin(a)
            h = .68+.41*sin(2*i)**2
            lathe('57843f', x,.88,z, [(0,.033),(h,.017)], 6)
            for j in range(5):
                leaf((x,.95+j*h*.18,z), a+2.4*j, .47, .12 if key=='ginger' else .04,
                     .085 if key=='ginger' else .14, '9fba40' if key=='ginger' else color)
            if key == 'ginger':
                lathe(color,x,.89+h,z,[(0,.054),(.11,.12),(.25,.02)],7)
    else:
        for i in range(5 if key != 'jasmine' else 9):
            a = 2.4*i
            x, z = .37*cos(a), .37*sin(a)
            h = 1.38+.35*cos(3*i)**2
            lathe('57843f', x,.88,z, [(0,.032),(h-.88,.021)], 6)
            leaf((x,.99,z), a, .49, .15, .235, '95bf55')
            size = .19 if key == 'jasmine' else .295
            for k in range(7):
                angle = k*2*pi/7
                def petal(r, y, w):
                    return (x+size*(r*cos(angle)-w*sin(angle)),h+size*y,
                            z+size*(r*sin(angle)+w*cos(angle)))
                pts = [petal(0,0,0),petal(.61,.32,-.33),
                       petal(1,1 if key=='lotus' else .54,0),petal(.61,.32,.33)]
                face(color,*pts)
                face('fff3ca',*reversed(pts))
            lathe('ffbe36',x,h,z,[(0,.06),(.115,.095),(.145,.055)],8)
    save('herb-'+key)


def icon(key=None, jar=False):
    image = Image.new('RGBA',(64,64))
    draw = ImageDraw.Draw(image)
    ink = '#291b22'
    color = '#'+COLORS.get(key,'cc8646')
    if jar:
        draw.polygon([(18,17),(46,17),(56,31),(53,50),(44,59),(20,59),(11,50),(8,31)],
                     '#87432e',ink,width=3)
        draw.rounded_rectangle((12,25,52,51),9,color,ink,width=2)
        draw.ellipse((14,11,50,24),'#f4b76b',ink,width=3)
        draw.ellipse((20,14,44,21),ink)
        if key:
            draw.rounded_rectangle((19,4,45,17),4,'#b67b45',ink,width=3)
            draw.line([(22,8),(41,8)],'#fbd787',3)
            draw.polygon([(32,27),(43,38),(32,49),(21,38)],'#ffe1a0',ink,width=2)
            draw.ellipse((28,34,36,42),color,ink,width=2)
        draw.line([(15,39),(17,31),(21,29)],'#fff0ca',3)
    else:
        for i in [-1,0,1]:
            x = 33+i*20
            draw.polygon([(29,55),(x-8,22),(x,4+abs(i)*9),(x+8,22),(34,55)],
                         color if key in ('lemongrass','indigo','camphor') else '#68ac49',ink,width=3)
            draw.line([(31,48),(x,19)],'#fff1a7',2)
        if key == 'ginger':
            for x,y in [(15,34),(28,43),(41,34),(48,24)]:
                draw.ellipse((x-10,y-9,x+9,y+10),color,ink,width=3)
                draw.line([(x-5,y-3),(x+2,y-5)],'#ffe4a7',3)
        elif key in ('lotus','jasmine','moon'):
            for j in range(6):
                x,y = 32+14*cos(j*pi/3),25+14*sin(j*pi/3)
                draw.ellipse((x-10,y-10,x+10,y+10),color,ink,width=3)
            draw.ellipse((23,16,41,34),'#ffbd42',ink,width=3)
        draw.rounded_rectangle((21,47,41,56),3,'#ec7541',ink,width=2)
    name = ('jar-' if jar else 'herb-')+key if key else 'clay-jar'
    image.save(UI/(name+'.png'))


if __name__ == '__main__':
    planter()
    icon(jar=True)
    for herb in COLORS:
        planter(herb)
        icon(herb)
        icon(herb,jar=True)
    lathe(wood,0,0,0,[(-.52,.045),(-.49,.082),(-.36,.066),(-.11,.042),(.14,.053),(.21,.038)])
    for y in [-.32,.11]:
        lathe(gold,0,y,0,[(0,.063),(.026,.063)])
    save('work-pestle')
