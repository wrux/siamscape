"""Regional greybox. Regenerate the marked RON sections, terrain and both map layers."""
from math import pi, sin, cos, hypot, atan
from random import Random
from pathlib import Path
import roads as roadside
import re
from chart_terrain import TerrainChart
import terrain
import geography
import suthep
import kolae
import bagan_temples
import chart_relief
import phraya
import ayutthaya
import sukhothai
import lamphun
import chiang_rai
import chiang_mai
import luang_prabang
import phousi
import sipsongbana
import hatyai
import thonburi
import popa
import jade_pass
import shell_bay
import phrae
import forest
import minerals
import field_shelter
import canopy
import crossings
import garlands
from geometry import lamp, save_with_cutaway, box, lathe, face, save, gold, wood, dark

assets=Path(__file__).resolve().parents[1]/'assets'
defs=assets/'definitions'
rng=Random(101)
# Map coordinates are east and south, in 128-unit chunks. Distances are compressed.
towns={
    'bangkok': ('Bangkok',0,0,0,12),
    'ayutthaya': ('Ayutthaya',0,-1,0,14),
    'sukhothai': ('Sukhothai',-1,-2,0,11),
    'lamphun': ('Lamphun',-2,-3,0,13),
    'chiang-mai': ('Chiang Mai',-2,-4,0,46),
    'chiang-rai': ('Chiang Rai',-1,-5,0,13),
    'bagan': ('Bagan',-4,-5,0,12),
    'luang-prabang': ('Luang Prabang',1,-4,0,16),
    'sipsongbana': ('Sipsongbana',-1,-6,0,10),
    'hatyai': ('Hatyai',-1,4,0,10),
}
roads=[
    [(0,0),(0,-1),(0,-2),(-1,-2),(-1,-3),(-2,-3),(-2,-4),(-2,-5),(-1,-5),(-1,-6)],
    [(-2,-5),(-3,-5),(-4,-5)],
    [(-2,-4),(-1,-4),(0,-4),(1,-4)],
    [(-1,-5),(-1,-4),(-1,-3)],
    [(0,0),(0,1),(0,2),(-1,2),(-1,3),(-1,4)],
]
cities={(x,z):key for key,(_,x,z,_,_) in towns.items()}
prefabs=[]; objects=[]; blocked=[]; districts=[]
landscape=[]
def num(x):
    return str(round(float(x),3))
def tup(*v):
    return '('+','.join(map(num,v))+')'

def register(name,extra=''):
    save(name)
    prefabs.append(f'(id: "{name}", model: Some("models/{name}.glb"), {extra}parts: []),')

# Some landscape passes prune old scenery after adding new objects.
# Never reuse an allocated ID when the list shrinks.
next_scenery_id=0
def place(kind,x,z,r=0,yaw=0,y=0,name=None):
    global next_scenery_id
    scenery_id=max(next_scenery_id,len(objects))
    next_scenery_id=scenery_id+1
    name=name or kind.replace('_',' ').replace('-',' ').title()
    objects.append(f'(id: "region_{scenery_id}", name: "{name}", prefab: "{kind}", position: {tup(x,y,z)}, yaw: {num(yaw)}, collision_radius: {num(r)}),')

def panel(c,l,t,r,b,y):
    face(c,(l,y,t),(l,y,b),(r,y,b),(r,y,t))

def blocked_rect(x,z,r,b):
    blocked.append(tup(x,z,r,b)+',')

def tufts(rng, light, salt=False, west_bank=False):
    for k in range(340):
        x,z=rng.uniform(-63,63),rng.uniform(-63,63)
        if min(abs(x),abs(z))<4: continue
        for j in range(5):
            a=j*pi*.4
            w,h=.12,rng.uniform(.18,.54)
            if west_bank and x>23 and -29<z<4: continue
            if salt and -27<x<-7 and abs(z)<19: continue
            p=[(x-w*sin(a),-.07,z+w*cos(a)),(x+w*sin(a),-.07,z-w*cos(a)),(x+h*cos(a),h,z+h*sin(a))]
            face(light,*p)
            face(light,*reversed(p))

# Each of the four countryside palettes is a shared asset. Keep open road corridors.
palettes=[('567541','749248'),('648449','86a34a'),('758149','a4a550'),('8f774b','b69252')]
for i,(grass,light) in enumerate(palettes):
    if i == 1:
        # Reuse this field's seed, leaving the salt beds and dikes bare.
        salt_rng = Random()
        salt_rng.setstate(rng.getstate())
    if i==0:
        river_rng=Random()
        river_rng.setstate(rng.getstate())
        terrain.pasture(grass)
        tufts(river_rng,light,west_bank=True)
        register('country-thonburi')
    terrain.pasture(grass)
    tufts(rng,light)
    register('country-'+str(i))
    if i == 1:
        terrain.pasture(grass)
        tufts(salt_rng,light,True)
        register('country-salt')
# Half-road assets meet at chunk centres. Roads sit below bridge decks.
for length in (64,35):
    widths=[(rng.uniform(2.26,2.59),rng.uniform(2.26,2.59)) for _ in range(length)]
    for zone in roadside.SOILS:
        if length==35 and zone not in ('plain','coast'): continue
        roadside.trail(length,widths,zone)
        register(roadside.model(zone,length))
for width in crossings.FINISH:
    crossings.bridge(width)
    register('crossing-'+str(width))
# Chiang Mai brick wall sections and octagonal corner bastions.
box('81422a',0,.46,0,27,1.06,1.32)
box('77351e',0,2.08,0,27,2.18,1.32)
box('77351e',0,.12,0,27,.35,1.57)
box('ae6842',0,.32,0,27,.09,1.51)
for k in range(7):
    for j in range(18):
        x=-12.75+j*1.5
        c=rng.choice(['ac5434','99432a','ba6242','aa5d39'])
        if k%2 and not j:
            box(c,-13.125,.25+.434*k,0,.722,.407,1.375)
            box(c,13.125,.25+.434*k,0,.722,.407,1.375)
        else:
            box(c,x-.75*(k%2),.25+.434*k,0,1.465,.407,1.375)
for i in range(17):
    box('9d5034',-12.8+i*1.6,3.5,0,.91,.82,1.38)
box('d18c54',0,3.112,0,27,.132,1.52)
register('lanna-wall','sight_boxes: [(0.,0.,0.,27.,4.,1.5)], cutaway_model: Some("models/lanna-wall-low.glb"), ')
box('873f28',0,.38,0,27,.93,1.43)
box('b35435',0,.83,0,27,.1,1.54)
for j in range(18):
    box('ce8153',-12.75+j*1.5,.91,0,1.46,.12,1.56)
save('lanna-wall-low')
lathe('a95533',0,-.14,0,[(0,3.5),(4.1,2.87),(4.33,3.05)],12)
for k in range(12):
    y=k*.35
    lathe('743b2e',0,y,0,[(0,3.51-y*.15),(.052,3.52-y*.15)],12)
    a=k*pi/6
    lathe('b55c39',2.6*cos(a),4.18,2.6*sin(a),[(0,.54),(.83,.51)],6)
register('lanna-corner','sight_boxes: [(0.,0.,0.,6.,5.,6.)], cutaway_model: Some("models/lanna-corner-low.glb"), ')
lathe('a95533',0,-.14,0,[(0,3.5),(.93,3.35),(1.03,3.44)],12)
lathe('cd8151',0,.9,0,[(0,3.42),(.08,3.37)],12)
save('lanna-corner-low')
# Gatehouse
for side in [-1,1]:
    box('97462e',side*3.16,2.2,0,1.28,4.55,2.47)
    box(gold,side*3.16,4,0,1.47,.16,2.66)
    for y,w,h,c in [(.17,1.55,.45,dark),(.47,1.51,.15,'bd6b43'),(.59,1.42,.085,gold),(3.72,1.46,.23,dark)]:
        box(c,side*3.16,y,0,w,h,2.73)
    for front in [-1,1]:
        box('722622',side*3.16,2.12,front*1.26,.94,2.87,.1)
        for dx in [-.39,.39]:
            box('cf8f3a',side*3.16+dx,2.12,front*1.32,.047,2.87,.04)
        for h in [1.1,2.98]:
            box(gold,side*3.16,h,front*1.34,.32,.32,.06,roll=pi/4)
        box(dark,side*3.16,3.65,front*1.55,.18,.16,1.25)
        box(wood,side*3.16,3.36,front*1.63,.13,.87,.15,pitch=front*.8)
        lamp(side*3.16,2.98,front*2.01,.94)
box(dark,0,4.5,0,8.9,.68,2.67)
for front in [-1,1]:
    box('a33821',0,4.43,front*1.35,8.85,.49,.08)
    for j in range(-10,11):
        box(gold,j*.393,4.44,front*1.42,.206,.206,.072,roll=pi/4)
    for y in [4.14,4.74]:
        box('eca643',0,y,front*1.41,8.98,.092,.12)
    box('104838',0,4.43,front*1.54,2.54,.92,.17)
    for y in [3.98,4.88]:
        box(gold,0,y,front*1.64,2.68,.078,.1)
    for j in range(-2,3):
        size=.48-.107*abs(j)
        box(gold,j*.47,4.43,front*1.65,size,size,.09,roll=pi/4)
        box('ac3926',j*.47,4.43,front*1.71,size*.49,size*.49,.06,roll=pi/4)
for k in range(3):
    for side in [-1,1]:
        for i in range(-12,13):
            box('b54b2c',i*(10.1-1.55*k)/24,5.19+k*.66,side*(1.15-.18*k),.061,.065,2.53-.36*k,pitch=.43*side)
        box('9d3426',0,5.09+k*.66,side*(1.15-.18*k),10.4-1.55*k,.183,2.55-.36*k,pitch=.43*side)
        box('ebaa49',0,4.61+k*.75,side*(2.26-.34*k),10.48-1.55*k,.156,.15)
        lathe(gold,side*(4.85-.72*k),5.51+k*.61,0,[(0,.17),(.94,.02)],7)
lanterns=', '.join(f'(kind: Paper, position: {tup(i*3.16,2.98,j*2.01)}, size: 0.94, lumens: 105000.)' for i in [-1,1] for j in [-1,1])
register('lanna-gate',f'sight_boxes: [(0.,3.8,0.,10.,4.,5.),(-3.16,0.,0.,1.3,4.,2.5),(3.16,0.,0.,1.3,4.,2.5)], cutaway_model: Some("models/lanna-gate-low.glb"), lamps: [{lanterns}], ')
for side in [-1,1]:
    box('97462e',side*3.16,.46,0,1.4,1.08,2.47)
    box('d98a4e',side*3.16,1.,0,1.55,.17,2.65)
save('lanna-gate-low')
luang_prabang.hall(register)
bagan_temples.build(register)
# Brick sanctuary spires for the plains of Bagan and the old river capital.
for n in range(4):
    box('a95932',0,.31+n*.65,0,8-n*.81,.63,8-n*.81)
    box('d47f42',0,.61+n*.65,0,8.13-n*.81,.14,8.13-n*.81)
box('b46437',0,4.31,0,5,3.48,5)
for s in [-1,1]:
    box('562d24',0,3.94,2.51*s,1.5,2.7,.06)
    box('562d24',2.51*s,3.94,0,.06,2.7,1.5)
    for t in [-1,1]:
        lathe('c48046',2.18*s,6,2.18*t,[(0,.68),(.73,.58),(1.9,.014)],8)
# Four stepped lintels and projecting brick pilasters catch the side light.
for i in range(4):
    def brick(c,x,y,z,w,h,d):
        for _ in range(i):
            x,z,w,d=-z,x,d,w
        box(c,x,y,z,w,h,d)
    for side in (-1,1):
        for x in (.93,2.17):
            brick('8f4128',side*x,4.24,2.59,.34,3.23,.24)
            brick('ca7640',side*x,4.24,2.737,.2,2.97,.1)
            for h in (2.83,3.04,5.13,5.36):
                brick('e4a153',side*x,h,2.67,.41,.11,.28)
        for j in range(3):
            brick('bd6133',side*(.91-.18*j),5.44+.18*j,2.63,.55,.2,.51)
    for j in range(4):
        brick('c56e3b',0,2.58+.16*j,2.67-.05*j,1.62-.16*j,.18,.9-.1*j)
    for j in range(9):
        brick('e3984c',(j-4)*.57,5.87,2.61,.36,.21,.39)
for h,w,col in [(5.61,5.46,'863923'),(5.73,5.72,'df8c4c'),(6,5.85,'b7653a'),(6.11,5.97,'ecaa5a')]:
    box(col,0,h,0,w,.12,w)
for i in range(9):
    lathe('b96b38',0,6+.58*i,0,[(0,2.86-i*.27),(.21,2.91-i*.27),(.61,2.48-i*.26)],8)
lathe(gold,0,11,0,[(0,.67),(.53,.47),(2.93,.02)],12)
register('brick-prang','sight_boxes: [(0.,0.,0.,8.,7.,8.),(0.,6.,0.,5.,8.,5.)], ')
phousi.build(register,rng)
# Atlas and rotating minimap are baked from the same roads, buildings and water as the world.
detail=TerrainChart()
rect=detail.rect
dot=detail.dot
town_grass={}
for x in range(-4,3):
    for z in range(-6,5):
        X,Z=x*128,z*128
        key=cities.get((x,z))
        biome=3 if x<=-3 and z<=-4 else (1 if z>0 else (2 if z<-3 else 0))
        rect(X-64,Z-64,X+64,Z+64,['547445','59804a','717945','a78053'][biome])
        if key and key!='bangkok':
            town_grass[key]=palettes[biome][0]
        if not key: place({(-1,3):'country-salt',(-1,0):'country-thonburi'}.get((x,z),'country-'+str(biome)),X,Z)
        if key: continue
        for j in range(12):
            dx,dz=rng.choice([-1,1])*rng.uniform(10,57),rng.choice([-1,1])*rng.uniform(11,58)
            kind=rng.choice(['tree','small_palm','palm']) if biome!=3 else 'small_palm'
            place(kind,X+dx,Z+dz,.87,rng.random()*6)
            dot(X+dx,Z+dz,4,'385736')
        if (x,z) in [pt for route in roads for pt in route]:
            place('court_lamp',X+4,Z+4,.55,-1.7)
            place('teak_home',X+13,Z-12,4,-.4)
            rect(X+10,Z-15,X+16,Z-9,'945a32')
edges=set()
for route in roads:
    for start,end in zip(route,route[1:]):
        for p,q in [(start,end),(end,start)]:
            if (p,q) in edges: continue
            edges.add((p,q))
            x,z=p[0]*128,p[1]*128
            u,v=q[0]-p[0],q[1]-p[1]
            inset=29 if (x,z)==(0,0) else 0
            yaw={(1,0):pi/2,(-1,0):-pi/2,(0,1):0,(0,-1):pi}[(u,v)]
            place(roadside.model(roadside.zone(x+32*u,z+32*v),64-inset),x+u*inset,z+v*inset,0,yaw,.006 if u else 0)
            if p not in cities:
                scatter=Random(str((p,q)))
                for s in [-1,1]:
                    for d in range(12,64,15):
                        t=d+scatter.uniform(-2,1)
                        side=s*scatter.uniform(4.,5.4)
                        landscape.append(('wild-verge',x+u*t+v*side,z+v*t-u*side,0,yaw))
                        if scatter.random()<.42:
                            a,b=x+u*(t+2)+v*s*7,z+v*(t+2)-u*s*7
                            landscape.append(('banana-clump',a,b,.57,scatter.random()*6))
                            dot(a,b,2,'466637')
            detail.road(x,z,x+64*u,z+64*v)
# Preserve hand-authored Bangkok.
def strip(data):
    return re.sub(r' *// BEGIN REGION .*?// END REGION\n','',data,flags=re.S)
world=strip((defs/'world.ron').read_text())
world=re.sub('        \\(id: "grove_.*?\n','',world)
for x,z,r,b,c in [(-9,-28,9,28,'b09773'),(-34,-28,-18,28,'baaa85'),(-39,-8,-34,2,'baaa85'),(12,-29,31,29,'be9e71'),(34,-45,52,45,'337982'),(33,-1,53,1,'b87b4e'),(-11,39,7,51,'be906b')]:
    rect(x,z,r,b,c)
for l in world.splitlines():
    m=re.search(r'prefab: "(.*?)", position: \((.*?),.*?,(.*?)\)',l)
    if not m: continue
    kind,x,z=m[1],float(m[2]),float(m[3])
    if 'palm' in kind or kind=='tree': dot(x,z,3,'335938')
    elif 'house' in kind or 'stall' in kind or kind=='teak_home': rect(x-3,z-2,x+3,z+2,'874732')
    elif kind in ('temple','chedi'): dot(x,z,4,'eda938')
    if 'interaction: Some' in l and 'patrol:' not in l: dot(x,z,1.4,'ffdc57')
hills=[]
for key,(name,cx,cz,ex,ez) in towns.items():
    X,Z=cx*128,cz*128
    districts.append(f'(id: "{key}", name: "{name}", city: true, bounds: {tup(X-60,Z-60,X+60,Z+60)}, entry: {tup(X+ex,Z+ez)}),')
    if key=='bangkok': continue
    def obj(kind,x,z,r=0,yaw=0,h=0):
        place(kind,X+x,Z+z,r,yaw,h)
        if kind in ('palm','small_palm','tree'): dot(X+x,Z+z,3,'345132')
        elif kind in ('temple','brick-prang','chedi','bell_pavilion',bagan_temples.IVORY,bagan_temples.BRICK): dot(X+x,Z+z,4,'ffd36a')
        elif r>2: rect(X+x-r,Z+z-r,X+x+r,Z+z+r,'864531')
    # Tiled centre, radial lanes and narrow verges.
    terrain.pasture(town_grass[key])
    old_water = {'ayutthaya': (86,62,86,62), 'lamphun': (106,), 'chiang-rai': (110,),
                 'sukhothai': (19,)*4, 'sipsongbana': (116,), 'hatyai': (104,)}
    if key in old_water:
        register('plaza-'+key)
        place('plaza-'+key,X,Z)
        # Preserve glint sequences in the remaining legacy towns.
        for length in old_water[key]:
            for _ in range(2*int(length*1.4)):
                rng.random()
        continue
    landscape.append(('plaza-paving',X,Z))
    rect(X-27,Z-26,X+27,Z+26,'b19360')
    for j in [-1,1]:
        rect(X-26,Z+3*j,X+26,Z+3*j,'985d39')
        rect(X+3*j,Z-26,X+3*j,Z+26,'985d39')
    def barrier(l,t,r,b,c='337e87'):
        blocked_rect(X+l,Z+t,X+r,Z+b)
        rect(X+l,Z+t,X+r,Z+b,c)
    def river(x,z,length,width,vertical,bridge=True):
        def pos(u,v):
            return (x+u,z+v) if vertical else (x+v,z+u)
        a=length/2; w=width/2
        l,t=pos(-w,-a);r,b=pos(w,a)
        second = key=='chiang-mai' and z==37 and not vertical
        terrain.riverbed(x,z,length,width,vertical,bridge,rng,
                         (chiang_mai.WEST,) if second else ())
        # Use each reach's own seed so changes on one river leave the others alone.
        scatter=Random(str((key,x,z)))
        for s in [-1,1]:
            yaw=(0 if vertical else -pi/2)+(pi if s>0 else 0)
            for direction in [-1,1]:
                for j in range(7 if bridge else 4,int(a)-2,13):
                    offset=direction*(j+scatter.uniform(-.36,.36))
                    dx,dz=pos(s*w,offset)
                    if bridge or s==1:
                        landscape.append(('reed-bank',X+dx,Z+dz,0,yaw))
                    if j<10 or scatter.random()<.55:
                        dx,dz=pos(s*(w-1.58),offset)
                        landscape.append(('lotus',X+dx,Z+dz,0,yaw,.018))
        if bridge:
            if second:
                barrier(l,t,*pos(w,chiang_mai.WEST-crossings.HALF_LANE))
                barrier(*pos(-w,chiang_mai.WEST+crossings.HALF_LANE),*pos(w,-crossings.HALF_LANE))
            else:
                barrier(l,t,*pos(w,-crossings.HALF_LANE))
            barrier(*pos(-w,crossings.HALF_LANE),r,b)
            obj('crossing-'+str(width),x,z,0,pi/2 if vertical else 0)
            rect(X+l if vertical else X+x-2,Z+z-2 if vertical else Z+t,X+r if vertical else X+x+2,Z+z+2 if vertical else Z+b,'cd9848')
        else: barrier(l,t,r,b)
    def homes(points):
        for i,(x,z) in enumerate(points):
            yaw=0 if z<0 else pi
            obj(['teak_home','canal_stilt_house'][i%2],x,z,4.35,yaw)
    if key=='chiang-mai':
        width=8
        for side in [-1,1]:
            river(0,side*37,74+width,width,False)
            river(side*37,0,74-width,width,True)
        for s in [-1,1]:
            obj('lanna-gate',0,30*s)
            obj('lanna-gate',30*s,0,0,pi/2)
            for t in [-1,1]:
                obj('court_lamp',3.8*t,42*s,.45,-t*1.57)
                obj('tree',11*t,44*s,.9)
                southwest=s==1 and t==-1
                obj('lanna-saen-pung' if southwest else 'lanna-wall',16.5*t,30*s)
                obj('lanna-wall',30*s,16.5*t,0,pi/2)
                obj('lanna-corner',30*s,30*t,3.4)
                a,b=sorted([t*2.37,t*30])
                if southwest:
                    barrier(a,29,chiang_mai.WEST-crossings.HALF_LANE,31,'923926')
                    barrier(chiang_mai.WEST+crossings.HALF_LANE,29,b,31,'923926')
                else:
                    barrier(a,30*s-1,b,30*s+1,'923926')
                barrier(30*s-1,a,30*s+1,b,'923926')
        obj('temple',-11,-10,5.65)
        obj('chedi',12,-12,3.26)
        homes([(-20,16),(-10,16),(10,16),(20,16),(21,-14)])
    if key=='luang-prabang':
        hills.append(f'(center: {tup(X,Z-11)}, radius: 22., summit: 6., height: 10.),')
        obj('phousi',0,-11)
        rect(X-22,Z-33,X+22,Z+11,'6c8738')
        place('phousi-spire',X,Z-11,3.1,0,10,name='Phousi Spire')
        obj('temple',-14,22,5.5)
        homes([(11,25),(22,25),(-4,-42)])
        place('khan-lotus-hall',luang_prabang.X,luang_prabang.Z,name='Lotus Hall')
    if key=='bagan':
        for i,(x,z) in enumerate([(-11,-10),(11,-10),(-16,11),(17,13),(32,-29),(-23,-28),(44,21),(-16,33),(20,38),(-14,-46),(8,-45)]):
            kind={1:bagan_temples.IVORY,3:bagan_temples.BRICK,7:bagan_temples.BRICK,
                  9:bagan_temples.BRICK}.get(i,'brick-prang' if i%3!=2 else 'chedi')
            obj(kind,x,z,4.7)
    for s in [-1,1]:
        for t in [-1,1]:
            if key=='luang-prabang':
                if s==1 and t==1:
                    obj('court_lamp',5.28,-9.2,.45,-1.57,10)
                else:
                    obj('court_lamp',s*4,t*5-11,.45,-s*1.57,10)
                obj('court_lamp',s*3,t*23-11,.45,-s*1.57)
                for u,v in [(8,16),(14,10),(18,18)]:
                    obj('tree',s*u,t*v-11,.9,0,(22-max(u,v))*.625-.35)
            else:
                obj('court_lamp',s*4,t*5,.45,-s*1.57)
            obj('tree' if key!='bagan' else 'palm',s*49,t*45,.95)
    register('plaza-'+key)
    place('plaza-'+key,X,Z)

from rice_lane import build as rice_lane
rice_lane(prefabs, objects, districts, place, blocked_rect, rect, dot, tup)

terrain.courtyard()
register('plaza-paving')
terrain.reed_bank()
register('reed-bank')
for zone in roadside.SOILS:
    roadside.verge(zone)
    register(roadside.verge_model(zone))
terrain.banana()
save_with_cutaway('banana-clump',1.2)
prefabs.append('(id: "banana-clump", model: Some("models/banana-clump.glb"), sight_boxes: [(0.,1.2,0.,2.8,2.4,2.8)], cutaway_model: Some("models/banana-clump-low.glb"), parts: []),')
garlands.build()
for extra in landscape:
    kind,x,z,*_=extra
    if kind=='wild-verge' and abs(x-popa.X)<6 and -646<z<-643:
        continue
    if kind=='wild-verge':
        place(roadside.verge_model(roadside.zone(x,z)),*extra[1:],name='Wild Verge')
    else:
        place(*extra)
for side in [-1,1]:
    for s in [-1,1]:
        for dx,dz in [(7,44),(18,43),(44,9),(43,19),(23,24),(8,24)]:
            px,pz=-256+side*dx,-512+s*dz
            place('banana-clump',px,pz,.57,side*s*1.31)
            dot(px,pz,2,'466637')
        garlands.stations(objects,side,s,dot,tup)
from lantern_lane import build as lantern_lane
lantern_lane(prefabs, objects, place, dot, rect, blocked_rect, tup)
from peacock import build as peacock_market
peacock_market(prefabs, objects, dot, tup)

from parasol import build as parasol_lane
parasol_lane(prefabs, objects, districts, place, dot, rect, blocked_rect, tup)

from silk_landing import build as silk_landing
silk_landing(prefabs, objects, districts, place, dot, rect, tup)
from pond_watch import build as pond_watch
pond_watch(prefabs, objects, place, dot, tup)
from storehouse import build as storehouse
storehouse(towns, prefabs, objects, dot, tup)
from drum_run import build as drum_run
drum_run(prefabs, objects, place, dot, tup)

from ring_court import build as ring_court
ring_court(prefabs, objects, dot, tup)

from bagan import build as bagan_plains
trail_groups=[]
bagan_plains(prefabs, objects, districts, place, dot, tup, trail_groups)

from mill_bend import build as mill_bend
mill_bend(prefabs, objects, districts, place, blocked_rect, rect, dot, tup)

from salt_gardens import build as salt_gardens
salt_gardens(prefabs, objects, districts, place, blocked_rect, rect, dot, tup)

from kite_meadow import build as kite_meadow
kite_meadow(prefabs, objects, districts, place, rect, dot, tup)

from lotus_landing import build as lotus_landing
lotus_landing(prefabs, objects, districts, place, dot, tup)

from carvers import build as carvers
carvers(prefabs, objects, districts, place, dot, tup)

from moon_garden import build as moon_garden
moon_garden(prefabs, objects, districts, place, dot, tup, trail_groups)

from hinterland import build as hinterland
hinterland(objects, districts, hills, place, register, rect, dot, tup, trail_groups)

geography.fields(place,detail)
sipsongbana.fields(place,detail)
from paddy_farms import build as farms
paddy_groups=farms(prefabs, objects, districts, place, rect, dot, tup)
from quarries import build as quarries, SITES
seam_groups=quarries(prefabs,objects,districts,dot,tup)
from fisheries import build as fisheries
seam_groups.extend(fisheries(prefabs,objects,districts,place,blocked_rect,rect,dot,tup))

from paddy_farms import wayside
wayside(prefabs, objects)
from crystal_bank import build as crystal_bank
bank = next(site for site in SITES if site[0]=='temple_crystal')
crystal_bank(prefabs,objects,dot,rect,tup,*bank[3:5])
seam_groups.extend(paddy_groups)
seam_groups.extend(trail_groups)
from artisans import build as artisans
artisans(prefabs, objects, dot, tup)

from sugar_grove import build as sugar_grove
seam_groups.append(sugar_grove(prefabs,objects,districts,place,dot,tup))

ayutthaya.build(objects,districts,place,register,detail,blocked_rect,tup)
sukhothai.build(objects,districts,place,register,detail,blocked_rect,tup,seam_groups)
lamphun.build(objects,districts,place,register,detail,blocked_rect,tup)
chiang_rai.build(objects,districts,hills,place,register,detail,blocked_rect,tup)
sipsongbana.build(objects,districts,hills,place,register,detail,blocked_rect,tup,seam_groups)
hatyai.build(objects,districts,place,register,detail,blocked_rect,tup)
thonburi.build(objects,districts,place,register,detail,blocked_rect,tup)
geography.build(objects,districts,hills,place,register,detail,blocked_rect,tup,seam_groups)

popa.build(objects,districts,hills,place,register,detail,blocked_rect,tup,seam_groups)

jade_pass.build(objects,districts,place,register,detail,blocked_rect,tup,seam_groups)
shell_bay.build(objects,place,register,detail,blocked_rect,tup,seam_groups)

phrae.build(objects,districts,place,register,detail,blocked_rect,tup,seam_groups)

forest.forest_floor(objects,register,place)
minerals.landmarks(SITES,register,place,blocked_rect,detail)

field_shelter.build(objects,districts,seam_groups,register,place,detail,tup)

canopy.regional(objects,register,geography.RIDGE)

phraya.build(objects,districts,place,register,detail,blocked_rect,tup,seam_groups)

chiang_mai.build(place,register,detail,districts,tup)

kolae.build(objects,districts,place,register,detail,blocked_rect,tup,seam_groups)

luang_prabang.build(objects,districts,register,place,detail,blocked_rect,tup,seam_groups)

phousi.plant(place,detail)

import shan
shan.build(objects,districts,place,register,detail,tup,seam_groups)

import yo_yak
yo_yak.build(objects,districts,register,tup,seam_groups,detail)

# Grade-specific roots are part of the hillside. Skip the flat forest mats.
suthep.grove(objects,seam_groups,tup,geography.RIDGE[0])

import palm_lane
palm_lane.build(objects,districts,register,place,detail,tup,seam_groups)

# A north-up route chart. City names are live UI controls in the game.
from atlas import draw_atlas
atlas=draw_atlas(towns,roads)
chart_relief.plot(detail,world.splitlines()+objects)
detail.save(assets/'ui/terrain.png', assets/'ui/region.png')
atlas.save(assets/'ui/routes.png')

def section(name,lines):
    return '    // BEGIN REGION '+name+'\n'+''.join('        '+line+'\n' for line in lines)+'    // END REGION\n'
world=world.replace('    blocked: [(33.55,-45.4,52.45,-1.01),(33.55,1.01,52.45,45.4)],','    blocked: [\n        (33.55,-45.4,52.45,-1.01),(33.55,1.01,52.45,45.4),\n    ],')
for name,lines in [("station_groups",seam_groups),("districts",districts),('blocked',blocked),('objects',objects)]:
    a=world.index('    ],',world.index('    '+name+': ['))
    world=world[:a]+section(name,lines)+world[a:]
# Reuse the rendered banks for client-side currents and breaking waves.
watercourses=['watercourses: [']
for path in [*(river[1] for river in geography.RIVERS), phraya.CANAL, phraya.LOWER]:
    watercourses.append('(surf:false, banks:['+','.join(tup(*row) for row in path)+']),')
watercourses.append('(surf:true, banks:[')
for z in range(192,577):
    watercourses.append(tup(z,geography.coast(z),320)+',')
watercourses.extend([']),','],'])
world=world.replace('    districts: [',section('watercourses',watercourses)+'    districts: [')
world=world.replace('    districts: [',section('hills',['hills: [',*hills,'],'])+'    districts: [')
from stream_bounds import bake
(defs/'world.ron').write_text(bake(world, assets))
prefab=strip((defs/'prefabs.ron').read_text())
(defs/'prefabs.ron').write_text(prefab.replace('[\n','[\n'+section('prefabs',prefabs),1))
