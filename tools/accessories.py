"""Equipment overlays in elbow and torso joint coordinates."""
from math import pi, cos, sin
from geometry import box, lathe, save, gold, dark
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

if __name__=='__main__':
    wraps()
    basket()
    sash()
