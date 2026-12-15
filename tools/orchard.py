"""Build the coconut court, cookhouse, harvest baskets and press."""
from math import pi, cos, sin
from random import Random
from geometry import lathe, face, box, wood, dark, rim, gold, save, save_with_cutaway
from characters import oval, body

rng = Random(144)
ivory, jade, scarlet = 'ffebbf', '17786a', 'ae3824'

def fruit(x,y,z,split=False):
    lathe('849132' if not split else '834224',x,y,z,
          [(-.21,.09),(-.11,.19),(.04,.215),(.12,.20)] + ([] if split else [(.23,.08)]),12)
    if split:
        lathe(ivory,x,y+.12,z,[(0,.186),(.012,.175)],12)
        lathe('cdb887',x,y+.132,z,[(0,.119),(.01,.108)],12)
    else:
        lathe('544225',x,y+.23,z,[(0,.067),(.04,.04)],7)

def hamper(full):
    lathe('ac6e34',0,0,0,[(0,.55),(.21,.67),(.72,.8),(.76,.8)],24)
    for i in range(12):
        y=.06+i*.06
        r=min(.57+y*.45,.62+y*.27)
        lathe('dfa755',0,y,0,[(0,r),(.028,r+.01)],24)
    for i in range(18):
        a=i*pi/9
        def stake(r,y,t):
            return (r*cos(a+t),y,r*sin(a+t))
        face('905126',stake(.59,0,-.034),stake(.84,.74,-.034),stake(.84,.74,.034),stake(.59,0,.034))
    lathe('784122',0,.715,0,[(0,.85),(.08,.85)],24)
    lathe('45231a',0,.795,0,[(0,.78),(.01,.78)],24)
    if full:
        for k in range(7):
            fruit(.53*sin(k*2*pi/7),.892+rng.random()*.065,.53*cos(k*2*pi/7))
        for k in range(3):
            fruit(.25*sin(k*2*pi/3),1.14,.25*cos(k*2*pi/3))
        fruit(0,1.45,0)
    save('coconut-basket' if full else 'coconut-empty')

def bench(width):
    for side in [-1,1]:
        for z in [-.43,.43]:
            box(dark,side*(width/2-.14),.43,z,.14,.94,.14)
        box(rim,0,.74,side*.44,width,.175,.14)
        box(gold,0,.74,side*.52,width,.021,.03)
    for i in range(5):
        box([wood,rim][i%2],0,.9,(i-2)*.23,width+.08,.14,.225)

def press():
    bench(2.15)
    for side in [-1,1]:
        box(wood,side*.47,1.61,-.18,.128,1.45,.18)
        for y in [1.24,2.16]:
            box(gold,side*.47,y,-.18,.14,.064,.19)
    box(dark,0,2.03,-.18,1.35,.21,.23)
    lathe('744025',0,1.45,-.18,[(0,.09),(1,.09)])
    for i in range(9):
        lathe(rim,0,1.56+i*.089,-.18,[(0,.11),(.042,.117)])
    box(wood,0,2.388,-.18,1.14,.078,.08,.12)
    lathe(wood,0,1.28,-.18,[(0,.29),(.36,.34)],16)
    for i in range(3):
        lathe('473532',0,1.31+i*.133,-.18,[(0,.307+i*.018),(.044,.311+i*.018)],16)
    box(rim,0,1.304,.187,.112,.084,.33)
    lathe(jade,0,.97,.29,[(0,.117),(.163,.243),(.197,.25)],16)
    lathe(ivory,0,1.158,.29,[(0,.236),(.012,.236)],16)
    for side in [-1,1]:
        fruit(side*.77,1.18,.16,True)
    save('milk-press')

def cookhouse():
    bench(3.2)
    for s in [-1,1]:
        box(dark,s*1.5,1.59,-.5,.165,3.32,.165)
        box(rim,s*1.5,2.98,.12,.135,.13,1.84)
        box(wood,s*1.5,2.62,-.04,.12,.115,1.18,pitch=-.74)
        box(dark,s*1.48,2.79,.735,.03,.47,.03)
        for y in (2.29,2.78):
            lathe('613621',s*1.48,y,.735,[(0,.126),(.062,.126)])
        lathe('d96a2a',s*1.48,2.34,.735,[(0,.13),(.12,.234),(.315,.234),(.45,.13)],16)
        for j in range(4):
            lathe(gold,s*1.48,2.46+.06*j,.735,[(0,.239),(.012,.239)],16)
        lathe(scarlet,s*1.48,2.1,.735,[(0,.048),(.19,.021)])
    box(dark,0,3.11,.91,3.96,.14,.13)
    # Layered palm thatch with scalloped ends and a woven red fascia.
    for i in range(40):
        x=(i-19.5)*.103
        for k in range(3):
            box(rng.choice(['c28e49','e4b465','d59d54']),x,3.265+.23*k,.695-.72*k,.107,.115,.94+rng.random()*.17,pitch=.28)
        box(scarlet,x,3.055,1.056,.104,.21+.09*cos(x*7.64),.04)
    for i in range(-4,5):
        box(gold,i*.41,3.065,1.088,.095,.095,.022,pi/4)
    lathe('933c24',0,.97,0,[(0,.38),(.19,.45),(.4,.395)],16)
    lathe('fa8123',0,1.35,0,[(0,.366),(.13,.41)],16)
    lathe('33252a',0,1.42,0,[(0,.39),(.18,.54),(.43,.537),(.48,.582)],20)
    lathe('f1822a',0,1.898,0,[(0,.518),(.015,.518)],20)
    for i in range(7):
        a=i*2.4
        oval(['d14824','5c9233','ffd58e'][i%3],.31*cos(a),1.916,.31*sin(a),.088,.027,.049,7)
    box('b9804b',.414,2.032,0,.069,.74,.068,-.51)
    for s in [-1,1]:
        box('412b24',s*.6,1.77,0,.25,.084,.155)
        lathe(jade,s*1.1,.97,0,[(0,.2),(.3,.289),(.35,.275)],16)
        lathe(ivory,s*1.1,1.32,0,[(0,.28),(.032,.28)],16)
        for i in range(9):
            oval('d34823' if s>0 else '6ea435',s*1.1+.15*cos(i*2.4),1.364+.014*i,.14*sin(i*2.4),.043,.101,.049,6,i*.74)
    save_with_cutaway('orchard-kitchen',2.45)

def path_lamp():
    lathe('6f6552',0,-.07,0,[(0,.51),(.18,.49),(.23,.31),(.59,.23),(.65,.33)],12)
    lathe(dark,0,.58,0,[(0,.112),(2.48,.099)],8)
    for y in [.66,.79,2.8,2.98]:
        lathe(gold,0,y,0,[(0,.125),(.055,.125)],8)
    box(wood,0,2.89,.36,.118,.145,1.16)
    box(rim,0,2.584,.25,.094,.109,.79,pitch=-.76)
    lathe(dark,0,2.62,.78,[(0,.026),(.27,.026)],8)
    lathe('ec7025',0,1.98,.78,[(0,.16),(.12,.31),(.56,.31),(.68,.16)],12)
    for i in range(7):
        lathe(scarlet,0,2.11+i*.069,.78,[(0,.316),(.018,.316)],12)
    for y in [1.96,2.605]:
        lathe(dark,0,y,.78,[(0,.19),(.091,.19)],12)
        lathe(gold,0,y+.04,.78,[(0,.197),(.018,.197)],12)
    lathe(scarlet,0,1.59,.78,[(0,.081),(.34,.031),(.39,.06)],10)
    save('court-lamp')

def court():
    # Worn laterite yard with a path between the houses and stepping stones to the canal.
    for row in range(14):
        for i in range(12):
            if row<6 and i not in (5,6): continue
            if row in (6,13) and i in (0,11): continue
            x=-11+i*1.5
            z=30+row*1.48
            for k in range(2):
                box(rng.choice(['b7895f','be9469','af825e','bf9265']),x+.75,-.06,z+.37+.74*k,1.478,.107,.72)
    # Jasmine medallion around the open centre of the yard.
    for radius, width, color in [(2.08,.095,'7d4631'),(1.94,.051,'efb854'),(1.84,.064,'7d4631')]:
        for i in range(64):
            def arc(n,r):
                a=n*pi/32
                return (-2+r*cos(a),.003,45+r*sin(a))
            face(color,arc(i,radius),arc(i+1,radius),arc(i+1,radius+width),arc(i,radius+width))
    for i in range(12):
        a=pi*i/6
        for color,h,w,l in [('91492e',.004,.217,.713),('e8b467',.006,.16,.6)]:
            def petal(u,v):
                return (-2+u*cos(a)-v*sin(a),h,45+u*sin(a)+v*cos(a))
            face(color,petal(.98-l,0),petal(.98,w),petal(.98+l,0),petal(.98,-w))
    for j in range(24):
        x=7.55+j*1.06
        z=45.5-.11*j
        for k in range(2):
            box(rng.choice(['99846c','b59170','c1a77d']),x,-.058,z+k*.85+rng.uniform(-.08,.08),.97,.107,.78)
    for j in range(6):
        for k in range(2):
            box('b59170',31.55+k*.88,-.058,42.1-j*.91,.821,.107,.842)
    save('orchard-court')

if __name__=='__main__':
    hamper(True)
    hamper(False)
    press()
    cookhouse()
    path_lamp()
    court()
    body(True,'ploy','e4902e')

    from PIL import Image, ImageDraw
    from geometry import OUT
    for item in ['coconut','coconut-milk','prawn-curry']:
        im=Image.new('RGBA',(128,128))
        d=ImageDraw.Draw(im)
        def ellipse(rect,col,stroke=4):
            d.ellipse(rect,fill='#'+col,outline='#291d1a' if stroke else None,width=stroke)
        if item=='coconut':
            ellipse((10,12,99,110),'819131')
            ellipse((18,23,54,77),'b8c941',0)
            ellipse((46,10,69,26),'60401d')
            ellipse((31,49,118,118),'8a4924')
            ellipse((31,44,118,95),'fff1cf')
            ellipse((47,54,102,84),'c5a677',0)
        elif item=='coconut-milk':
            ellipse((15,35,111,117),jade)
            ellipse((86,40,126,95),gold)
            ellipse((95,53,116,80),jade)
            d.rectangle((33,26,91,65),fill='#28897b',outline='#291d1a',width=4)
            ellipse((20,15,103,51),gold)
            ellipse((28,20,96,44),ivory)
            d.polygon([(59,68),(77,85),(59,103),(41,85)],fill='#ffd977')
            ellipse((52,79,66,92),scarlet,0)
        else:
            ellipse((9,30,119,113),'215e62')
            ellipse((6,19,122,89),ivory)
            ellipse((14,27,114,81),'eb7126')
            for x,y in [(42,52),(84,55)]:
                d.arc((x-17,y-16,x+17,y+15),20,270,fill='#9d3222',width=16)
                d.arc((x-15,y-14,x+15,y+13),22,270,fill='#ffcf89',width=10)
            ellipse((47,30,77,43),'67913d',2)
            ellipse((52,55,68,72),'83ae3e',2)
        im.resize((64,64),Image.Resampling.LANCZOS).save(OUT.parent/'ui'/(item+'.png'))
