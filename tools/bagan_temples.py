"""Dry-zone temples. Axial halls and stepped masonry share a 4.7-unit footprint."""
from math import pi, sin, cos
from geometry import box, face, lathe, lower

IVORY='ochre-ivory-hall'
BRICK='ochre-red-terraces'


def temple(register, ivory):
    stone,light,recess,trim = (('ebd6ad','fff1cb','ad7953','e5a034') if ivory else
                              ('a74b2d','ce7540','713322','e4904d'))
    # Each hall is built looking outwards. Keep the arch segments normal to
    # the facade so the stone surround catches low light from either side.
    def point(x,y,z):
        for _ in range(direction):
            x,z=-z,x
        return (x,y,z)

    def block(color,x,y,z,w,h,d):
        if direction%2:
            w,d=d,w
        box(color,*point(x,y,z),w,h,d)

    def opening(x,y,z,r,h):
        block('392326',x,y+h/2,z,2*r,h,.045)
        for s in (-1,1):
            block(recess,x+s*r*1.12,y+h/2,z+.024,r*.25,h,.14)
            block(light,x+s*r*1.24,y+h/2,z+.07,r*.12,h,.15)
            block(trim,x+s*r*1.15,y+h,z+.08,r*.48,.11,.24)
        # Pointed arch of two circular arcs meeting on the centreline.
        def arc(i,k,depth):
            a=i*pi/15
            return point(x+s*r*(2*k*cos(a)-1),y+h+2*k*r*sin(a),z+depth)
        for s in (-1,1):
            for i in range(5):
                a,b=(i,i+1) if s>0 else (i+1,i)
                face('392326',point(x,y+h,z+.021),arc(a,1,.021),arc(b,1,.021))
                face(light if i%2 else trim,arc(a,1,.12),arc(a,1.14,.12),
                     arc(b,1.14,.12),arc(b,1,.12))
                face(recess,arc(a,1,.026),arc(a,1,.12),arc(b,1,.12),arc(b,1,.026))
        block(trim,x,y+h+1.8*r,z+.08,.21,.25,.15)

    def pinnacle(x,y,z,k):
        lathe(light,x,y,z,[(0,.46*k),(.16*k,.46*k),(.23*k,.34*k),
              (.52*k,.25*k),(.78*k,.17*k),(.86*k,0)],8)
        lathe(trim,x,y+.68*k,z,[(0,.2*k),(.11*k,.24*k),(.73*k,.015)],8)

    for y,w,h,col in [(.13,6.44,.4,recess),(.38,6.29,.12,light),(.53,6.02,.2,stone),
                       (.68,6.28,.13,trim),(2.11,5.95,2.74,stone),(3.46,6.11,.18,recess),
                       (3.61,6.32,.14,light)]:
        box(col,0,y,0,w,h,w)
    for direction in range(4):
        for i in range(4):
            block(light if i%2 else stone,0,.088+i*.18,4.22-i*.17,1.92,.185,.47)
        block(stone,0,1.64,3.39,2.51,3.31,.96)
        for y,w,col in [(.68,2.65,trim),(3.24,2.69,recess),(3.38,2.86,light),
                        (3.53,2.54,stone),(3.68,2.25,light),(3.83,1.97,trim)]:
            block(col,0,y,3.44,w,.15,1.05)
        opening(0,.72,3.88,.62,1.32)
        for s in (-1,1):
            opening(s*2.07,1.09,2.986,.31,1.05)
            for x,z in [(1.04,3.91),(2.82,3.02)]:
                block(light,s*x,1.95,z,.21,2.42,.15)
                for y in (.9,2.64,3.1):
                    block(trim,s*x,y,z,.34,.118,.25)
            pinnacle(*point(.93*s,3.76,3.56),.63)
        pinnacle(*point(2.65,3.65,2.65),1.18)

    for i in range(5):
        w=5.28-i*(.69 if ivory else .84)
        y=3.68+i*.65
        box(stone,0,y+.29,0,w,.62,w)
        box(recess,0,y+.53,0,w+.09,.087,w+.09)
        box(light,0,y+.625,0,w+.25,.12,w+.25)
        for direction in range(4):
            block(trim,0,y+.28,w/2,.67,.52,.17)
            block(recess,0,y+.26,w/2+.1,.41,.38,.055)
            if i<3:
                pinnacle(*point(w/2-.17,y+.66,w/2-.17),.67-i*.09)
    if ivory:
        # Fluted gilded tower and multi-tier parasol.
        for i in range(10):
            w=2.53-.076*i-.011*i*i
            y=6.92+.34*i
            box('c57a24',0,y+.16,0,w,.35,w)
            for direction in range(4):
                for x in (-.33,0,.33):
                    block('ffcc51',x*w,y+.17,w*.49,w*.21,.32,.22)
            box('ffe287',0,y+.31,0,w+.09,.065,w+.09)
        lathe(trim,0,10.28,0,[(0,.59),(.24,.73),(.52,.53),(1.47,.14),(2.94,.018)],12)
        for i in range(4):
            r=.48-i*.085
            lathe('ffda6a',0,11.64+i*.28,0,[(0,r),(.06,r),(.21,.06)],12)
    else:
        for i in range(3):
            w=1.58-i*.32
            box(stone,0,7.14+i*.36,0,w,.37,w)
            box(light,0,7.31+i*.36,0,w+.08,.084,w+.08)
    lower(IVORY if ivory else BRICK,.78,
          '(0.,0.,0.,6.,4.,6.),(0.,0.,0.,2.6,4.,7.8),(0.,0.,0.,7.8,4.,2.6),'
          '(0.,4.,0.,4.5,3.,4.5),(0.,7.,0.,2.4,'+('6.' if ivory else '1.3')+',2.4)',register)


def build(register):
    for ivory in (True,False):
        temple(register,ivory)
