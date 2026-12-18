"""A compressed reach of the Chao Phraya west of the original Bangkok ward."""
from math import cos, sin, pi
from random import Random
from geometry import box, lathe, face, verts, lower, gold
from terrain import slab
from river_town import channels

X=-60
BANK=[(-12,-62),(-6,-62),(0,-52),(3,-40),(11,-25),(9,-13),(8,-5),
      (8,5),(12,16),(13,28),(8,41),(0,53),(-5,61),(-12,61),
      (-13,54),(-10,44),(-5,32),(-6,20),(-8,5),(-8,-5),
      (-6,-20),(-10,-31),(-17,-42),(-18,-54)]
IVORY='fff4d9'
MINT='389588'
RED='b54232'
BLUE='295c84'


def chart(draw,xy):
    draw.polygon([xy(X+x,z) for x,z in BANK],'#337f89','#699381')
    draw.line([xy(-89,0),xy(-39,0)],'#bc8346',4)


def prang(register,small):
    """Porcelain floral inlays around a stepped, fluted tower with four stairs."""
    scale=.46 if small else 1.
    def band(y,r,h,c):
        lathe(c,0,y,0,[(0,r),(.24*h,r+.08),(.75*h,r+.08),(h,r)],16)
    def flower(a,r,y,size,c):
        # Tangent-plane petals, wound outwards.
        def pt(u,v):
            return r*cos(a)+u*sin(a),y+v,r*sin(a)-u*cos(a)
        for i in range(8):
            t=i*pi/4
            def leaf(u,v):
                return pt(size*(u*cos(t)-v*sin(t)),size*(v*cos(t)+u*sin(t)))
            face(c if i%2 else IVORY,pt(0,0),leaf(.54,-.22),leaf(1,0),leaf(.54,.22))
        face(gold,pt(-size*.22,0),pt(0,-size*.22),pt(.22*size,0),pt(0,.22*size))
    for j in range(3):
        y,r=j*1.42,4.7-j*.68
        band(y,r,.24,'b6a085')
        band(y+.24,r-.14,.15,IVORY)
        lathe(MINT if j!=1 else BLUE,0,y+.39,0,[(0,r-.28),(.71,r-.28)],16)
        for k in range(16):
            flower((k+.5)*pi/8,(r-.28)*cos(pi/16)+.012,y+.74,.34,RED)
        band(y+1.1,r-.12,.09,gold)
        band(y+1.19,r,.23,IVORY)
    for j in range(4):
        start=len(verts)
        for k in range(16):
            box('d2c1a8',0,(k+.5)*.265,5.32-k*.16,1.18,.27,.36)
        for sign in (-1,1):
            box(IVORY,sign*.68,2.31,4.12,.22,.27,4.98,pitch=1.027)
            box(MINT,sign*.68,2.46,4.12,.23,.11,4.98,pitch=1.027)
        box('523b39',0,5.24,2.58,1.22,1.98,.2)
        lathe(gold,0,4.3,2.77,[(0,.4),(.3,.29),(.56,.39),(.81,.16),(1.,.24),(1.54,0)],8)
        for sign in (-1,1):
            box(RED,sign*.69,5.29,2.68,.2,2.02,.34)
            box(gold,sign*.38,6.56,2.7,.16,1.19,.22,roll=sign*.77)
        for i in range(start,len(verts)):
            x,y,z,u,v,w,*rest=verts[i]
            for _ in range(j):
                x,z,u,w=z,-x,w,-u
            verts[i]=(x,y,z,u,v,w,*rest)
    lathe(IVORY,0,4.26,0,[(0,2.6),(2.8,2.6),(3.2,2.9)],16)
    for i in range(9):
        y=7.46+i
        r=2.81-.115*i-.018*i*i
        band(y,r,.16,MINT if i%2 else RED)
        band(y+.16,r+.03,.15,IVORY)
        lathe('e5d2b9',0,y+.31,0,[(0,r-.06),(.7,r-.21)],16)
        for k in range(16):
            a=k*pi/8
            lathe(IVORY,r*.91*cos(a),y+.28,r*.91*sin(a),[(0,.135*r),(.32,.135*r),(.95,0)],5)
            if not small and i<6:
                flower(a+pi/16,r*cos(pi/16),y+.62,.28,BLUE if i%2 else MINT)
    lathe(gold,0,16.46,0,[(0,.85),(.28,.93),(.72,.48),(.89,.63),(1.46,.2),(2.95,0)],12)
    for y in (17.98,18.26,18.54):
        band(y,.26-(y-18)*.24,.08,gold)
    for i,v in enumerate(verts):
        verts[i]=(*(n*scale for n in v[:3]),*v[3:])
    sight=','.join('('+','.join(str(round(n*scale,3)) for n in b)+')'
                   for b in [(0,0,0,8.6,4.3,8.6),(0,4.3,0,5.2,7,5.2),(0,11.3,0,3.1,5.2,3.1)])
    lower('dawn-satellite' if small else 'dawn-prang',1.42*scale+.01,sight,register)


def build(objects,districts,place,register,detail,blocked_rect,tup):
    rng=Random(1824)
    chart(detail.draw,detail.xy)
    channels(list(zip(BANK,BANK[1:]+BANK[:1])),X,0,blocked_rect,rng,north_road=False)
    register('phraya-bend')
    place('phraya-bend',X,0)
    place('crossing-16',X,0,0,pi/2)
    for x,z in [(-69,-62),(-73,-59),(-68,61),(-72,58)]:
        place('talus',x,z,2.1)
    for x,z in [(-68,-34),(-61,-27),(-53,-18),(-65,-10),(-55,11),(-64,19),(-50,26),(-55,35),(-64,46)]:
        place('lotus',x,z,0,rng.random()*pi,.02)
    for x,z in [(-77,-45),(-72,-36),(-57,-39),(-50,-25),(-66,-19),(-52,-9),
                (-67,8),(-49,15),(-48,31),(-66,35),(-70,45),(-60,52)]:
        place('reed-bank',x,z,0,rng.random()*pi)
    place('fruit_canoe',-56,-10,0,-.18)
    place('flower_canoe',-64,13,0,.17)
    place('fruit_canoe',-58,26,0,-.22)
    for small in (False,True):
        prang(register,small)
    detail.rect(-103,-27,-75,2,'e5c393')
    detail.road(-89,0,-44,0)
    detail.road(-44,0,-38,2.5)
    for x in range(-103,-38):
        for z in range(-27 if x<-75 else -2,2):
            if -68<=x<-52: continue
            tile=rng.choice(['dcbf9f','e0c8a9','d5b594','e2c09b'])
            if x in (-103,-76) and z<-2 or z in (-27,1): tile='a4543c'
            offset=max(0,x+44)*.5
            slab(tile,x+89,z+13+offset,1,1,.025)
    # Inlaid lotus medallion under the offering tray and a border of alternating tiles.
    for x in range(-103,-75):
        for z in (-13.5,14.5):
            u=x+89.5
            face(IVORY,(u-.42,.031,z),(u,.031,z+.42),(u+.42,.031,z),(u,.031,z-.42))
            slab(MINT if x%2 else BLUE,u-.14,z-.14,.28,.28,.035)
    for i in range(16):
        a=i*pi/8
        def pt(r,t):
            return r*cos(a+t),.038,8+r*sin(a+t)
        face(MINT if i%2 else RED,pt(.85,0),pt(1.9,.18),pt(2.6,0),pt(1.9,-.18))
        face(IVORY,pt(2.6,0),pt(1.9,.18),pt(2.8,0),pt(1.9,-.18))
    lathe(gold,0,.027,8,[(0,1.33),(.014,1.33)],32)
    register('dawn-paving')
    place('dawn-paving',-89,-13)
    place('dawn-prang',-89,-13,5.24)
    detail.dot(-89,-13,5,'ffdc86')
    for x in (-99,-79):
        for z in (-23,-3):
            place('dawn-satellite',x,z,2.41)
            detail.dot(x,z,2.5,'fff3cd')
    for x,z in [(-70,-3),(-70,3),(-50,-3),(-50,3),(-95,-7),(-83,-7),(-95,-19),(-83,-19)]:
        place('court_lamp',x,z,.45)
    for x,z in [(-104,-8),(-104,-22),(-98,5),(-80,6),(-74,-21),(-73,-12),
                (-47,-14),(-46,10),(-95,-30),(-82,-30),(-75,16),(-43,27)]:
        place('palm',x,z,.77,rng.random()*6)
        detail.dot(x,z,2.5,'386449')
    for x,z in [(-83,15),(-91,14),(-103,17),(-84,-39),(-94,-42)]:
        place('canal_stilt_house',x,z,4.1,pi if z>0 else 0)
        detail.rect(x-3,z-3,x+3,z+3,'995b3e')
    for key,name,kind,action,x,z in [
        ('dawn_flowers','Marigolds','marigold-pot','string_garland',-72,3),
        ('dawn_tray','Dawn Offering Tray','garland-tray','lay_garland',-89,-5)]:
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{kind}", position: {tup(x,0,z)}, '
                       f'collision_radius: 1.06, interaction: Some("{action}")),')
    districts.insert(0,'(id: "dawn_court", name: "Court of Dawn", bounds: (-105.,-30.,-69.,8.), entry: (-89.,1.)),')
