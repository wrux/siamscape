"""Equipment overlays in elbow and torso joint coordinates."""
from math import pi, cos, sin
from geometry import box, lathe, save, gold, dark, face, verts
from characters import form, oval, band, linen, red

def wraps():
    oval('ab2b29',0,-.319,.055,.084,.106,.101,12)
    for i in range(8):
        z=.011+i*.005
        r=.106-i*.0026
        lathe(gold if i in (0,6) else red if i%2 else 'e44831',0,-.09-i*.029,z,
              [(0,r),(.028,r+.002)],14)
    oval(linen,0,-.322,.146,.053,.054,.022)
    box('b52827',0,-.324,.169,.057,.057,.008,pi/4)
    save('crimson-wraps')

def basket():
    # Widen the bamboo weave towards a dark, open rim.
    for side in (-1,1):
        for x,y,z,angle in [(.195,1.496,.145,.26),(.182,1.49,-.139,.33)]:
            box('77391d',side*x,y,z,.066,.38,.05,-side*angle)
            box('d38d39',side*x,y,z,.029,.38,.055,-side*angle)
        box('a7662e',side*.242,1.657,0,.063,.042,.268)
    lathe('935323',0,1.01,-.391,[(0,.162),(.53,.239)],18)
    for i in range(18):
        a=2*pi*i/18
        for j in range(6):
            r=.171+j*.014
            oval('efbf6c' if (i+j)%2 else 'be7935',r*cos(a),1.062+.084*j,-.391+r*sin(a),.046,.05,.046,6)
    for j in range(7):
        r=.187+.014*j
        lathe('6a3a1e' if j in (0,3,6) else 'e3a552',0,1.012+.084*j,-.391,[(0,r),(.026,r)],18)
    lathe(dark,0,1.541,-.391,[(0,.233),(.005,.232)],18)
    for i in range(3):
        lathe('f2cf75',0,1.552+i*.014,-.391,[(0,.258),(.011,.258)],18)
        lathe('421e1c',0,1.563+i*.014,-.391,[(0,.219),(.002,.219)],18)
    save('woven-pack')

def sash():
    form('154391',[(1.02,.269,.212,0),(1.078,.284,.207,0),(1.185,.264,.194,0)],18)
    for i in [0,1]:
        band(gold,1.024+i*.135,.278-i*.006,.215-i*.012,.012)
    for side in [-1,1]:
        for y,z,w in [(1.104,.228,.141),(.966,.236,.123),(.839,.257,.105)]:
            x=side*(.122+.15*(1.104-y))
            box('1c48a8',x,y,z,.159,.168,.047,.12*side)
            for j,c in enumerate([gold,'0db6bf','fff3b5']):
                box(c,x,y,z+.03+j*.006,w*(1-.28*j),w*(1-.28*j),.007,pi/4)
        for i in range(4):
            box(gold,side*(.105+.033*i),.71,.26,.014,.122,.02)
    save('river-belt')

def harness():
    # The straps sit just above the shoulder cloth on the rig.
    for s in (-1,1):
        box('61301d',s*.17,1.482,.173,.044,.39,.04,-s*.24)
        box(gold,s*.17,1.478,.197,.022,.055,.018,-s*.24)
        box('713b26',s*.214,1.679,0,.046,.045,.366)
        box('68301e',s*.113,1.464,-.241,.052,.476,.042,-s*.52)


def folded_parasol():
    # Fold alternating pleats around the shaft. The pale diamonds echo the
    # painted petals on the open canopy at Chiang Mai's display stands.
    lathe('82441e',0,0,0,[(-.81,.032),(.82,.032)],12)
    lathe(dark,0,0,0,[(-.86,.046),(-.65,.052),(-.62,.037)],12)
    for y in (-.84,-.7,-.635):
        lathe(gold,0,y,0,[(0,.052),(.024,.052)],12)
    for i in range(32):
        def point(j,y,r):
            radius=r*(.72 if j%2 else 1)
            return radius*cos(j*pi/16),y,radius*sin(j*pi/16)
        for y,h,r,t,c in [(-.45,-.38,.182,.166,'9a182b'),(-.38,-.34,.166,.158,linen),
                          (-.34,-.22,.158,.144,'e8442b'),(-.22,.17,.144,.115,'ed4230'),
                          (.17,.21,.115,.112,gold),(.21,.56,.112,.087,'d82229'),
                          (.56,.62,.087,.078,linen),(.62,.71,.078,.034,'b92821')]:
            face('a32028' if i%2 and c not in (linen,gold) else c,
                 point(i,y,r),point(i,h,t),point(i+1,h,t),point(i+1,y,r))
        face('762034',(0,-.45,0),point(i,-.45,.182),point(i+1,-.45,.182))
    lathe(gold,0,.72,0,[(0,.055),(.06,.055),(.14,.004)],10)
    for y in (-.09,.035):
        lathe('2c5052',0,y,0,[(0,.14),(.047,.14)],16)
        lathe(gold,0,y+.014,0,[(0,.142),(.014,.142)],16)
    # Raise the tip beside the brim and keep the handle clear of the hips.
    a=.74
    for i,(x,y,z,u,v,w,*rest) in enumerate(verts):
        verts[i]=(x*cos(a)+y*sin(a),1.44+y*cos(a)-x*sin(a),z-.404,
                  u*cos(a)+v*sin(a),v*cos(a)-u*sin(a),w,*rest)
    harness()
    save('folded-parasol')


def feather_fan():
    from peacock import train
    harness()
    train(0,1.06,-.372,.95,5)
    for j in range(6):
        lathe(gold if j in (0,4) else 'a52654',0,.834+j*.052,-.374,
              [(0,.054+j*.009),(.054,.063+j*.009)],10)
    oval(gold,0,1.154,-.445,.143,.137,.037,12)
    oval('12675e',0,1.154,-.47,.102,.102,.031,12)
    box(linen,0,1.154,-.503,.086,.086,.012,pi/4)
    save('feather-mantle')


if __name__=='__main__':
    wraps()
    basket()
    sash()
    folded_parasol()
    feather_fan()
