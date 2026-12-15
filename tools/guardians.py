"""Painted yak guardians, lotus oil lamps and the Wat Saphan entry court."""
from math import cos, sin, pi
from random import Random
from geometry import face, box, lathe, save

gold, bronze, light = 'efae32', 'ad571f', 'ffdc6a'
red, white, ink = 'bd3525', 'fff3cd', '261924'


def oval(c,x,y,z,w,h,d,sides=10):
    last=None
    for k in range(7):
        a=k*pi/6-pi/2
        ring=[(x+w*cos(a)*cos(i*2*pi/sides),y+h*sin(a),z+d*cos(a)*sin(i*2*pi/sides)) for i in range(sides)]
        if last:
            for i in range(sides):
                face(c,last[i-1],ring[i-1],ring[i],last[i])
        last=ring


def band(x,y,z,r,h=.12):
    lathe(bronze,x,y,z,[(0,r),(.4*h,r+.027),(h,r)],12)
    lathe(light,x,y+h*.44,z,[(0,r+.03),(h*.38,r+.03)],12)


def gem(x,y,z,size,c):
    box(gold,x,y,z,size,size,.06,pi/4)
    box(c,x,y,z+.033,size*.62,size*.62,.05,pi/4)


def guardian(name,skin,cloth,lit):
    # Stepped stone, a lacquered pedestal and alternating inset diamonds.
    for y,w,h,c in [(.11,2.04,.22,'d1ae84'),(.26,1.94,.1,white),(.44,1.77,.27,red),
                    (.61,1.93,.12,gold),(.74,1.81,.14,'e4c799')]:
        box(c,0,y,0,w,h,w*.88)
    for i in range(-3,4):
        gem(i*.234,.44,.79,.128,cloth)
    for side in (-1,1):
        x=side*.395
        oval(skin,x,1.,.095,.263,.22,.42)
        for i in range(4):
            oval(gold,x+(i-1.5)*.096,.95,.462,.052,.075,.062,7)
        lathe(skin,x,1.,0,[(0,.21),(.53,.24),(1.01,.28)],12)
        for y in (1.08,1.25,1.68):
            band(x,y,0,.252,.105)
        oval(cloth,x,1.9,0,.39,.42,.47)
        band(x,1.62,0,.337)
        gem(x,1.89,.465,.24,red)
    lathe(cloth,0,1.94,0,[(0,.79),(.24,.75),(.45,.54),(1.,.74),(1.18,.69)],16)
    for y,r in [(1.97,.79),(2.22,.72),(2.39,.572),(3.,.73)]:
        band(0,y,0,r)
    for i in range(16):
        a=i*pi/8
        x,z=cos(a),sin(a)
        oval(light,.69*x,2.61,.69*z,.055,.16,.055,6)
        oval(gold,.83*x,2.13,.83*z,.076,.108,.076,6)
    box(red,0,1.75,.64,.56,1.17,.1)
    for s in (-1,1):
        box(gold,.28*s,1.75,.714,.059,1.22,.06)
        # Shoulder caps and wrists curve inwards beneath the lamp.
        oval(skin,.81*s,2.78,0,.263,.47,.291)
        oval(gold,.8*s,3.07,0,.367,.235,.372)
        lathe(gold,.972*s,3.13,0,[(0,.154),(.19,.117),(.52,.006)],8)
        band(.838*s,2.61,0,.27)
        oval(skin,.82*s,2.46,.17,.253,.253,.34)
        for j in range(5):
            oval(skin,s*(.81-.105*j),2.43+.053*j,.28+.157*j,.188,.198,.19,8)
        oval(gold,.58*s,2.55,.664,.207,.225,.186)
        oval(skin,.308*s,2.71,.989,.243,.191,.214)
        for i in range(3):
            oval(skin,.264*s,2.624+.071*i,1.155,.138,.046,.062,7)
    for i in range(3):
        gem(0,1.43+i*.29,.738,.196,cloth)
    gem(0,2.29,.79,.28,red)

    # Broad painted mask. Raised cheek scrolls, tusks and brows cast real shadows.
    lathe(gold,0,3.,0,[(0,.64),(.21,.71),(.33,.43)],16)
    oval(skin,0,3.71,0,.632,.644,.538,16)
    oval(ink,0,3.457,.427,.493,.207,.136)
    oval(red,0,3.45,.448,.451,.149,.138)
    for i in range(-3,4):
        box(white,i*.075,3.472,.591-.003*i*i,.067,.069,.027)
    for s in (-1,1):
        oval(skin,.571*s,3.7,0,.187,.28,.113)
        oval(gold,.642*s,3.71,.081,.106,.241,.068)
        gem(.641*s,3.454,.12,.175,red)
        oval(white,.263*s,3.842,.484,.203,.161,.116)
        oval(ink,.231*s,3.839,.565,.101,.113,.062)
        oval(white,.214*s,3.868,.62,.03,.033,.018,6)
        box(ink,s*.272,3.996,.565,.456,.087,.082,s*.39)
        box(light,s*.32,4.066,.545,.37,.041,.061,s*.4)
        for j in range(4):
            oval(gold,s*(.34+j*.055),3.63+.019*j*j,.444-.04*j,.064,.066,.044,7)
        lathe(white,.367*s,3.418,.548,[(0,.069),(.114,.058),(.292,.006)],8)
    oval(skin,0,3.696,.546,.194,.13,.127)
    for s in (-1,1):
        oval(ink,.084*s,3.668,.646,.044,.034,.027,6)
    gem(0,4.065,.586,.151,red)
    # A tiered gilded crown with a ring of tiny lacquer buds.
    lathe(gold,0,4.114,0,[(0,.674),(.22,.644),(.54,.421),(.88,.214),(1.72,.008)],16)
    for i in range(12):
        a=i*pi/6
        oval(cloth,.646*cos(a),4.258,.646*sin(a),.072,.108,.074,7)
        lathe(light,.533*cos(a),4.42,.533*sin(a),[(0,.102),(.32,.002)],7)
    for y,r in [(4.116,.65),(4.353,.638),(4.65,.43),(4.87,.307),(5.064,.19),(5.24,.13)]:
        band(0,y,0,r,.098)
    # Twin rings of petals open around the flame.
    lathe(bronze,0,2.67,1.03,[(0,.17),(.16,.35),(.305,.394)],12)
    for i in range(10):
        a=i*pi/5
        x,z=.33*cos(a),1.03+.33*sin(a)
        oval('ffb245' if lit else 'c7435c',x,2.969,z,.14,.212,.14,7)
        oval(light,x*1.13,2.864,1.03+1.13*(z-1.03),.109,.097,.109,7)
    if lit:
        lathe('ff7626',0,2.99,1.03,[(0,.18),(.28,.259),(.56,.117),(.87,.01)])
        lathe('fff28c',0,3.073,1.23,[(0,.09),(.161,.137),(.53,.003)])
    save('yak-'+name+('-lit' if lit else ''))


def court():
    rng=Random(221)
    # Join the existing terrace just above the grass and below the raised trim.
    box('916f4e',-1.6,-.04,0,5.2,.132,10.)
    for j in range(-5,5):
        for i in range(-4,1):
            x,z=i+.5,j+.5
            box(rng.choice(['d3b38a','c9a87c','bb946a','dfbc8c']),x,.032,z,.981,.014,.981)
    for i in range(24):
        a=i*pi/12
        def pos(r,da,y):
            return r*cos(a+da),y,r*sin(a+da)+.94
        face('d19849',pos(.03,0,.095),pos(1.96,pi/12,.095),pos(1.96,0,.095))
        face('297169' if i%2 else '9c3b24',pos(.27,0,.099),pos(1.16,.121,.099),
             pos(1.87,0,.099),pos(1.16,-.121,.099))
    # A short castellated terrace edge against the west lawn.
    x=-4.15
    box('efe0b9',x,.39,1,.37,.79,5.9)
    box('c38752',x,.81,1,.48,.083,6)
    for j in range(8):
        z=j*.8-1.8
        box(white,x,.965,z,.41,.28,.49)
        lathe(gold,x,1.08,z,[(0,.224),(.14,.171),(.45,.007)],8)
    save('guardian-court')


if __name__ == '__main__':
    court()
    for lit in (False,True):
        guardian('jade','1e897b','114d57',lit)
        guardian('indigo','345aa1','263d75',lit)
