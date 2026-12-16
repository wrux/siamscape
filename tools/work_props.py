"""Activity props. Origin at a palm or halfway between palms, +Z away from actor."""
from math import pi, cos, sin
from geometry import box, lathe, face, save, gold, wood, rim, dark, verts

straw, red, jade, cream = 'edae57', 'c3392b', '288978', 'ffeab3'


def hollow(color, x, y, z, profile, sides):
    # Only join the profile edges. Open vessels have no cap across the rim.
    def point(h, r, i):
        a = i*2*pi/sides
        return x+r*cos(a), y+h, z+r*sin(a)
    for (h,r),(k,s) in zip(profile,profile[1:]):
        for i in range(sides):
            face(color,point(h,r,i),point(k,s,i),point(k,s,i+1),point(h,r,i+1))


def basket():
    # The crossbar stays between the palms, just above the bent cane rim.
    box(wood,0,0,0,.68,.05,.05)
    for sign in [-1,1]:
        box(gold,.31*sign,0,0,.036,.064,.064)
        box(rim,.27*sign,-.091,0,.036,.2,.045)
    hollow(dark,0,0,0,[(-.48,0),(-.48,.191),(-.15,.29),(-.15,.255),(-.39,.17),(-.39,0)],16)
    for j in range(8):
        y=-.47+.04*j
        r=.205+j*.012
        hollow(straw if j%2 else rim,0,y,0,[(0,r),(.028,r+.01),(.028,r-.02),(0,r-.02)],16)
    for j in range(12):
        a=j*pi/6
        x,z=cos(a),sin(a)
        for sign in [-1,1]:
            face('865324',(.209*x,-.48,.209*z),(.3*x,-.15,.3*z),
                 (.3*x-sign*.035*z,-.15,.3*z+sign*.035*x))
    hollow(red,0,0,0,[(-.206,.304),(-.158,.303),(-.158,.256),(-.206,.256)],16)
    hollow(gold,0,0,0,[(-.16,.309),(-.13,.309),(-.13,.264),(-.16,.264)],16)
    save('work-creel')


def screen():
    box(cream,0,.004,.14,.53,.024,.42)
    for x in [-.27,.27]:
        box(wood,x,0,.14,.046,.045,.48)
    for z in [-.08,.36]:
        box(rim,0,0,z,.56,.052,.043)
        for x in [-.25,.25]:
            box(red,x,.003,z,.042,.06,.052)
    for j in range(6):
        box('e6b579',0,.018,j*.06,.475,.005,.009)
    save('work-screen')


def book():
    for sign in [-1,1]:
        angle=.18*sign
        box(red,sign*.139,0,0,.29,.035,.36,roll=angle)
        for y,color in [(.024,straw),(.041,cream)]:
            box(color,sign*.137,y,0,.273,.024,.33,roll=angle)
        for j in range(6):
            box(dark,sign*.137,.055,j*.043-.11,.17 if j%2 else .21,.006,.012,roll=angle)
    box(gold,0,.014,0,.033,.084,.384)
    box(jade,.067,.063,.078,.027,.025,.26)
    save('work-book')


def spoon():
    lathe(wood,0,0,0,[(-.64,.023),(-.14,.032),(.13,.038),(.18,.05),(.21,.029)])
    for h in [-.115,.104]:
        lathe(gold,0,h,0,[(0,.041),(.038,.041)])
    lathe(red,0,0,0,[(-.084,.036),(.108,.041)])
    hollow('435761',0,-.65,.098,[(0,0),(0,.045),(.04,.116),(.104,.142),(.104,.115),(.056,.084),(.05,0)],12)
    hollow('d4bb86',0,-.555,.098,[(0,.145),(.02,.144),(.02,.117),(0,.117)],12)
    save('work-ladle')


def sprigs():
    for i in range(5):
        a=(i-2)*.34
        box('659233',-.17*sin(a),.17*cos(a),0,.027,.59,.03,roll=a)
        for j in range(2):
            x,y,z=-.34*sin(a),.34*cos(a),.065*(j*2-1)
            pts=[(x,y-.12,0),(x-.082,y,z),(x-.12*sin(a),y+.16,z),(x+.082,y,z)]
            c=['43984c','8bb335','b7d74b'][(i+j)%3]
            face(c,*pts)
            face(c,*reversed(pts))
    lathe(red,0,.066,0,[(0,.087),(.062,.114)])
    lathe(gold,0,.11,0,[(0,.115),(.018,.116)])
    save('work-sprigs')


def fishing():
    # Rod tip and drop line follow the right palm through the lift animation.
    box(wood,0,0,0,.06,.06,.45)
    box(straw,0,.2,.88,.04,.04,1.5,0,-.28)
    box(rim,0,.45,1.96,.028,.028,.76,0,-.12)
    box(cream,0,.025,2.33,.008,.96,.008)
    lathe(red,0,-.47,2.33,[(0,.02),(.09,.058),(.15,.047)],8)
    lathe(cream,0,-.32,2.33,[(0,.047),(.07,.01)],8)
    save('work-rod')
    box(wood,0,0,.23,.06,.06,.92)
    hollow(straw,0,-.03,1.05,[(0,.41),(.05,.41),(.05,.38),(0,.38)],16)
    for j in range(16):
        a=j*pi/8
        for s in (-1,1):
            b=a+s*.52
            p=(.41*cos(a),0,1.05+.41*sin(a))
            q=(.16*cos(b),-.48,1.05+.16*sin(b))
            r=(p[0]+.017,p[1],p[2]+.014)
            face(cream,p,q,r)
            face(cream,p,r,q)
    for i in range(1,5):
        r=.41-.062*i
        hollow(jade,0,-i*.12,1.05,[(0,r),(.023,r+.01)],16)
    save('work-net')


def rice_sheaf():
    # Splayed stems converge inside the palm. Grain heads sag outwards.
    for i in range(-3, 4):
        a = i * .155
        dx, dy = sin(a), cos(a)
        z = (i % 3 - 1) * .032
        h = .46 - .015 * abs(i)
        box('b4b33f' if i % 2 else '839037', dx*.12, dy*.12, z,
            .019, h + .19, .019, roll=-a)
        tip = (dx*.62, dy*.54, z+.04)
        base = (dx*.14, dy*.14, z)
        leaf = [base, (dx*.42-.045, dy*.39, z+.034), tip, (dx*.42+.045, dy*.39, z+.034)]
        face('739834', *leaf)
        face('b5c94a', *reversed(leaf))
        for j in range(5):
            u = j/4
            x = dx*(h+.17*u) + (.014 if j%2 else -.014)
            y = dy*h + .105*u - .148*u*u
            lathe(cream if j%3 == 0 else straw, x, y, z-.04*u,
                  [(-.042,.006), (0,.029), (.04,.008)], 5)
    lathe(red, 0, .066, 0, [(0,.074), (.062,.091)])
    lathe(gold, 0, .098, 0, [(0,.09), (.014,.094)])
    save('work-sheaf')


def bamboo_bundle(roasting):
    # Lathe along Y, then turn the whole assembly onto the palm-to-palm X axis.
    stems = [(0,0,.39)] if roasting else [(0,.05,.49),(-.049,-.03,.44),(.049,-.03,.53)]
    for i,(x,z,h) in enumerate(stems):
        r = .077 if roasting else .046
        lathe(['669142','91b64d','43713c'][i], x, 0, z, [(-h,r),(h,r)])
        for end in (-1,1):
            lathe(cream, x, h*end, z, [(-.004,r),(.004,r)])
            lathe('f9e6c1' if roasting else dark, x, (h+.005)*end, z,
                  [(-.002,.77*r),(.002,.77*r)])
            lathe('b7c55e', x, (h-.063)*end, z, [(-.012,r*1.10),(.012,r*1.10)])
    for side in (-1,1):
        for j in (-1,0,1):
            radius = .084 if roasting else .11
            lathe(red if j == 0 else straw, 0, side*.17 + .026*j, 0,
                  [(-.013,radius),(.013,radius)], 12)
    if roasting:
        # Toasted underside, char marks and a bright folded leaf plug.
        for j in range(-2,3):
            box('72452b', 0, .05*j, -.073, .065, .032, .014, roll=.3*j)
        for side in (-1,1):
            box('adc63d' if side > 0 else '458434', side*.017,.413,0,
                .047,.124,.053,roll=-side*.44)
    for i,(x,y,z,nx,ny,nz,*color) in enumerate(verts):
        verts[i] = (y,-x,z,ny,-nx,nz,*color)
    save('work-khao-lam' if roasting else 'work-culms')


def harvest():
    rice_sheaf()
    bamboo_bundle(False)
    bamboo_bundle(True)


if __name__ == '__main__':
    harvest()
    fishing()
    basket()
    screen()
    book()
    spoon()
    sprigs()
