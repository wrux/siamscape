"""Activity props. Origin at a palm or halfway between palms, +Z away from actor."""
from math import pi, cos, sin
from geometry import box, lathe, face, save, gold, wood, rim, dark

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


if __name__ == '__main__':
    fishing()
    basket()
    screen()
    book()
    spoon()
    sprigs()
