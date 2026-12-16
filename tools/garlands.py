"""Chiang Mai temple square. Potted flowers and gilded offering trays."""
from math import cos, sin, pi
from PIL import Image, ImageDraw
from geometry import OUT, face, gold, lathe, save

JADE = '147d73'
TEAL = '134952'
CREAM = 'fff0b0'
ORANGE = 'f48214'
YELLOW = 'ffca26'
RED = 'ba2929'


def planter(full):
    lathe(TEAL,0,0,0,[(0,.77),(.14,.83),(.2,.68),(.48,.84),(.68,.9)],16)
    lathe(JADE,0,.18,0,[(0,.71),(.34,.93),(.39,.96)],16)
    lathe(CREAM,0,.56,0,[(0,.96),(.065,.96)],16)
    lathe(JADE,0,.62,0,[(0,.97),(.1,.99),(.16,.92)],16)
    lathe('49251d',0,.78,0,[(0,.84),(.025,.84)],16)
    for i in range(16):
        a=i*pi/8
        def p(angle,r,y):
            return cos(angle)*r,y,sin(angle)*r
        face(CREAM,p(a,.76,.24),p(a-.12,.85,.36),p(a,.925,.49),p(a+.12,.85,.36))
    for j in range(42):
        a=j*2.4
        r=.29+.42*(j%5)/4
        h=1.47-.48*r+.14*sin(j)
        def leaf(t,w,y):
            return (t*cos(a)-w*sin(a),y,t*sin(a)+w*cos(a))
        base=leaf(r*.55,0,.79)
        tip=leaf(r+.41,0,h-.18)
        mid=leaf(r,0,h)
        for side in [-1,1]:
            edge=leaf(r,.17*side,h-.13)
            for tri in [(base,mid,edge),(mid,tip,edge)]:
                face(['719535','97ae38','45783c'][j%3],*tri)
                face('34613b',*reversed(tri))
    if full:
        for j in range(20):
            a=j*2.4
            r=.185*j**.5
            x,z=r*cos(a),r*sin(a)
            h=1.72-.46*r+.09*sin(a*3)
            lathe('547332',x,.80,z,[(0,.032),(h-.8,.026)],5)
            lathe(ORANGE,x,h,z,[(-.16,.07),(-.045,.19),(.063,.165)],8)
            lathe(YELLOW if j%3 else 'ff9c18',x,h,z,[(.04,.175),(.122,.135),(.16,.058)],8)
    save('marigold-pot' if full else 'marigold-leaves')


def offering(full):
    lathe('792427',0,0,0,[(0,.87),(.13,.88),(.25,.66),(.38,.6),(.77,.34),(1.,.74)],12)
    for y,r in [(.1,.91),(.33,.69),(.68,.45),(.93,.76)]:
        lathe(gold,0,y,0,[(0,r),(.074,r*.94)],12)
    lathe('df8734',0,1,0,[(0,.76),(.11,.94),(.18,.95),(.22,.91)],16)
    lathe('862932',0,1.22,0,[(0,.84),(.035,.84)],16)
    if full:
        for j in range(24):
            a=j*pi/12
            lathe([YELLOW,ORANGE,CREAM,CREAM][j%4],.62*cos(a),1.36,.62*sin(a),
                  [(-.11,.07),(0,.14),(.12,.094)],6)
        for j in range(6):
            a=j*pi/3
            lathe(RED,.2*cos(a),1.32,.2*sin(a),[(-.06,.08),(.08,.14),(.24,.045)],7)
        lathe(CREAM,0,1.26,0,[(0,.126),(.48,.114)],8)
        lathe(YELLOW,0,1.74,0,[(0,.038),(.09,.085),(.32,0)],7)
    save('garland-lit' if full else 'garland-tray')


def sash():
    # Torso-local coordinates shared by all player outfits. The knot sits
    # forward of the right hip and the two strands fall clear of the legs.
    for i in range(24):
        a=i*pi/12
        x,z=.287*cos(a),.224*sin(a)
        y=1.11-.042*cos(a-.98)
        lathe([CREAM,CREAM,YELLOW,ORANGE][i%4],x,y,z,
              [(-.052,.026),(0,.057),(.052,.03)],7)
    for side in (-1,1):
        for i in range(6):
            x=.159+side*(.03+.012*i)
            y=1.041-i*.061
            z=.217+.009*i
            lathe(RED if i==5 else CREAM if i%2 else YELLOW,x,y,z,
                  [(-.046,.024),(0,.046),(.042,.035)],7)
    lathe(RED,.159,1.073,.224,[(-.082,.043),(0,.09),(.079,.054)],9)
    lathe(gold,.159,1.076,.302,[(-.033,.024),(.012,.042),(.038,.016)],8)
    save('marigold-sash')


def icon():
    im=Image.new('RGBA',(144,144))
    d=ImageDraw.Draw(im)
    for j in range(30):
        if j<20:
            x,y=72+46*cos(j*pi/10),55+37*sin(j*pi/10)
        else:
            i=(j-20)//2
            x,y=72+(-1)**j*(7+3*i),90+i*10
        c=RED if j>=28 else [ORANGE,YELLOW,CREAM,CREAM][j%4]
        d.ellipse((x-14,y-13,x+14,y+13),'#'+c,'#552517',3)
        d.ellipse((x-7,y-8,x+4,y-2),'#fff8b6')
    im.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/'ui/garland.png')


def build():
    for full in (False,True):
        planter(full)
        offering(full)
    sash()
    icon()


def stations(objects,side,s,dot,tup):
    corner=('n' if s<0 else 's')+('w' if side<0 else 'e')
    for key,name,kind,dx,dz,action,hint in [
        ('flowers','Marigolds','marigold-pot',4.6,16,'string_garland','A spool of thread sits beneath the leaves.'),
        ('tray','Offering Tray','garland-tray',8.4,4.1,'lay_garland','A shallow gilded tray for a ring of flowers.'),
    ]:
        x,z=-256+side*dx,-512+s*dz
        objects.append(f'(id: "{key}_{corner}", name: "{name}", prefab: "{kind}", position: {tup(x,0,z)}, collision_radius: 1.06, interaction: Some("{action}"), examine: Some("{hint}")),')
        dot(x,z,1.4,'ffdc57')


if __name__ == '__main__':
    build()
