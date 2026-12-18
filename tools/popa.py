"""Pilgrims' stair and timber clearings between the Bagan plain and eastern hills."""
from math import atan, cos, hypot, pi, sin
from random import Random
from geometry import box, face, foliage, lathe, lower, save
from bagan import loft
from terrain import slab

X,Z=-391,-670
BASE,TOP,H=15,7,12
OCHRE='ae4229'
GILT='eda828'
LIGHT='ffdc72'


def crag(register,rng):
    # The visible stair and the walkable slope use the same height function.
    def pt(d,t,side):
        x,z=t*d,d
        for _ in range(side):
            x,z=z,-x
        return x,H*(BASE-d)/(BASE-TOP),z
    for side in range(4):
        for j in range(-12,12):
            a,b=j/12,(j+1)/12
            face(rng.choice(['786654','83715f','685752','64594b']),
                 pt(BASE,a,side),pt(BASE,b,side),pt(TOP,b,side),pt(TOP,a,side))
        # Staggered rock columns and shelves break up the square collision profile.
        for i in range(-6,7):
            if side==0 and abs(i)<=1: continue
            u=rng.uniform(-.03,.03)+i/6
            for d in (13,10):
                x,y,z=pt(d,u,side)
                r=rng.uniform(1.32,2.1)
                h=y+rng.uniform(2.5,4.4)
                a,b,c=pt(d-1,u,side)
                if side==0 and abs(i)==2:
                    # Keep rock and canopy outside the handrails, even near the top.
                    x=a=(1 if i>0 else -1)*(2.35+1.2*r)
                loft(rng.choice(['514944','68584e','705c50','877463','735d50']),
                     [(x,-.15,z,r*1.2,r*1.2),(x,h*.6,z,r,r),
                      (a,h-.33,c,r*.83,r*.79),(a,h,c,.02,.02)],6)
                if rng.random()<.69:
                    foliage(rng,a,h-.12,c,r*.96,rng.choice(['375533','69833b','496535']))
    for i in range(32):
        box('d59560' if i%4 else 'f2c583',0,(i-.08)*H/32,BASE-(i+.5)/4,4,.42,.26)
    angle=atan(H/(BASE-TOP))
    for s in (-1,1):
        for dy,color,w in [(0,OCHRE,.32),(.36,LIGHT,.09)]:
            box(color,s*1.97,H/2+.73+dy,11,.22,w,hypot(H,BASE-TOP),pitch=angle)
        for i in range(9):
            z=BASE-i
            y=i*H/8
            box(OCHRE,s*1.97,y+.37,z,.28,1.42,.28)
            lathe(LIGHT,s*1.97,y+1.04,z,[(0,.21),(.17,.15),(.45,0)],8)
        for k in range(-7,7):
            for x,z in [(s*6.94,k+.5),(k+.5,s*6.94)]:
                if z>6.9 and abs(x)<2: continue
                box('fff0cd',x,H+.25,z,.98,.54,.98)
                box(OCHRE,x,H+.56,z,1,.12,1)
    for i in range(-7,7):
        for j in range(-7,7):
            slab(rng.choice(['bf704b','d08750','c57548']),i,j,.999,.999,H+.006)
    register('popa-crag')


def spire(x,y,z,s):
    def ring(c,h,profile,n=12):
        lathe(c,x,y+h*s,z,[(a*s,b*s) for a,b in profile],n)
    for i in range(4):
        r=1.74-i*.15
        ring('fff2cb' if i%2==0 else GILT,i*.24,[(0,r),(.21,r),(.25,r-.04)],8)
    ring(GILT,.96,[(0,1.19),(.23,1.27),(.56,.96),(1.25,.82),(1.53,.62),(1.78,.32)],20)
    for i in range(6):
        r=.59-i*.075
        ring(LIGHT if i%2 else GILT,2.73+i*.21,[(0,r),(.1,r+.05),(.22,r-.11)])
    ring('b87926',4,[(0,.11),(1.4,.02)])
    for i in range(3):
        r=.46-i*.12
        ring(LIGHT,4.17+i*.35,[(0,r),(.09,r),(.28,r*.18)])


def sanctuary(register):
    # Tiered eaves with the upper roof pulled in above the clerestory.
    for y,c,w in [(.17,'fff2cf',5),(.41,'ae472c',4.84),(.57,'f3c977',4.9)]:
        box(c,0,y,0,w,.29,3.7)
    box('903826',0,1.62,0,4.35,2.1,3.06)
    for s in (-1,1):
        for x in [-2,-1,0,1,2]:
            box('402d27',x,1.53,s*1.545,.72,1.68,.09)
            for dx in [-.39,.39]:
                box(GILT,x+dx,1.56,s*1.62,.11,1.9,.13)
            box(LIGHT,x,2.31,s*1.61,.75,.14,.1)
    for i in range(5):
        y=2.41+i*.85
        w=3.18-i*.48
        d=w*.77
        box('993523',0,y+.01,0,w*1.61,.5,d*1.65)
        for dy,c in [(0,GILT),(.095,'206052')]:
            base=[(u*w,y+dy,v*d) for u,v in [(-1,1),(1,1),(1,-1),(-1,-1)]]
            for j,p in enumerate(base):
                q=base[j-1]
                def top(a):return (a[0]*.51,a[1]+.74,a[2]*.51)
                face(c,q,p,top(p),top(q))
                if not dy:lathe(LIGHT,*p,[(0,.12),(.18,.09),(.43,.01)],6)
    spire(0,6.52,0,.56)
    lower('popa-hall',.76,'(0.,0.,0.,4.9,3.3,3.6),(0.,3.3,0.,3.4,3.4,2.6)',register)
    spire(0,0,0,1)
    lower('popa-spire',.98,'(0.,0.,0.,2.7,2.6,2.7),(0.,2.6,0.,1.,1.7,1.)',register)
    for lit in (True,False):
        lathe('813524',0,0,0,[(0,.98),(.19,1.),(.33,.75),(.57,.79),(.7,.98)],8)
        spire(0,.7,0,.36)
        for i in range(12):
            a=i*pi/6
            box(LIGHT if lit else '785036',.79*cos(a),.45,.79*sin(a),.18,.2,.18)
        if lit:
            save('leaf-shrine-gilded')
        else:
            register('leaf-shrine','pick_size: Some((1.85,2.55,1.85)), depleted_model: Some("models/leaf-shrine-gilded.glb"), recovery_lamps: [(kind: Flame, position: (0.,1.65,0.48), size: 0.7, lumens: 49000.)], ')


def build(objects,districts,hills,place,register,detail,blocked_rect,tup,groups):
    rng=Random(1777)
    crag(register,rng)
    sanctuary(register)
    hills.append(f'(center: {tup(X,Z)}, radius: {BASE}., summit: {TOP}., height: {H}.),')
    place('popa-crag',X,Z)
    for s in (-1,1):
        a,b=sorted((s*6.45,s*15.4))
        blocked_rect(X+a,Z-15.4,X+b,Z+15.4)
        a,b=sorted((s*1.85,s*6.45))
        blocked_rect(X+a,Z+6.45,X+b,Z+15.4)
    blocked_rect(X-6.45,Z-15.4,X+6.45,Z-6.45)
    detail.rect(X-15,Z-15,X+15,Z+15,'776547')
    detail.rect(X-7,Z-7,X+7,Z+7,'d8a15f')
    detail.road(X,Z+6,X,-640)
    for i in range(15):
        slab(rng.choice(['b58352','bf8b58','c89162']),-2,i,4,1,.016)
    register('pilgrim-way')
    place('pilgrim-way',X,Z+BASE)
    place('popa-hall',X,Z-2,0,0,H)
    blocked_rect(X-2.5,Z-3.9,X+2.5,Z-.12)
    for s in (-1,1):
        for z in (-4.5,2.64):
            place('popa-spire',X+4.56*s,Z+z,1.64,0,H)
            detail.dot(X+4.56*s,Z+z,1.6,'ffe570')
        for v in (19,24):
            place('court_lamp',X+s*2.8,Z+v,.43)
    def station(key,name,model,x,y,z,action,r,extra=''):
        objects.append(f'(id: "{key}", name: "{name}", prefab: "{model}", position: {tup(x,y,z)}, '
                       f'collision_radius: {r}, interaction: Some("{action}"), {extra}),')
    station('popa_leaf','Gilding Shrine','leaf-shrine',X,H,Z+1.85,'gild_shrine',.97,
            'examine: Some("Press gold leaf from the kiln below into the worn bronze squares."),')
    for x,z,angle in [(-401,-649,.13),(-411,-648,.3),(-381,-648,-.22),(-375,-630,pi),(-366,-630,pi)]:
        place('weaver-veranda',x,z,3.12,angle)
        detail.rect(x-3,z-2,x+3,z+2,'905236')
    for i,(x,z) in enumerate([(-413,-657),(-411,-661),(-409,-666)]):
        station('popa_gold_'+str(i),'Gold Deposit','seam-gold',x,0,z,'mine_gold',1.15,'alternatives: ["borrow_pickaxe"],')
        detail.dot(x,z,1.6,'f3bf41')
    groups.append('["popa_gold_0","popa_gold_1","popa_gold_2"],')
    station('popa_kiln','Gold Kiln','kiln',-405,0,-655,'make_gold_leaf',1.15,'alternatives: ["borrow_work_hammer"],')
    station('popa_buyer','Leaf Merchant','merchant',-399,0,-655,'trade_gold',.55)
    for k,x,z in [('tamarind',-390,-624),('old_teak',-364,-669)]:
        ids=[]
        for i,(u,v) in enumerate([(-6,-4),(-1,-6),(4,-5),(6,-1),(5,4),(1,6),(-4,5),(-6,1),(-1,0)]):
            key=f'popa_{k}_{i}'
            ids.append(f'"{key}"')
            a,b=x+u+rng.uniform(-.35,.35),z+v+rng.uniform(-.35,.35)
            station(key,'Tamarind' if k=='tamarind' else 'Old Teak','wood-'+k,a,0,b,'cut_'+k,.9,
                    f'alternatives: ["borrow_hatchet"], yaw: {rng.random()*6:.2f},')
            detail.dot(a,b,2.45,'415c37')
        groups.append('['+', '.join(ids)+'],')
        station('popa_fire_'+k,'Trail Hearth','grove-embers',x,0,z+(-9 if k=='tamarind' else 9),'burn_'+k,.85)
    for x,z in [(-384,-652),(-397,-646),(-403,-633),(-375,-659),(-377,-685),(-366,-652),
                (-362,-631),(-361,-649),(-363,-694),(-409,-682),(-398,-692),(-389,-688)]:
        place('dry-thorn',x,z,.7,rng.random()*6)
        detail.dot(x,z,2.4,'6a783d')
    districts.insert(0,'(id: "popa", name: "Popa Stair", bounds: (-415.,-690.,-354.,-615.), entry: (-391.,-644.)),')
