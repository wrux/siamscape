"""Regional greybox. Regenerate the marked RON sections, terrain and both map layers."""
from math import pi, sin, cos, hypot, atan
from random import Random
from pathlib import Path
import re
from PIL import Image, ImageDraw
from geometry import box, lathe, face, save, gold, wood, dark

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
def num(x):
    return str(round(float(x),3))
def tup(*v):
    return '('+','.join(map(num,v))+')'

def register(name,extra=''):
    save(name)
    prefabs.append(f'(id: "{name}", model: Some("models/{name}.glb"), {extra}parts: []),')

def place(kind,x,z,r=0,yaw=0,y=0,name=None):
    name=name or kind.replace('_',' ').replace('-',' ').title()
    objects.append(f'(id: "region_{len(objects)}", name: "{name}", prefab: "{kind}", position: {tup(x,y,z)}, yaw: {num(yaw)}, collision_radius: {num(r)}),')

def panel(c,l,t,r,b,y):
    face(c,(l,y,t),(l,y,b),(r,y,b),(r,y,t))

def blocked_rect(x,z,r,b):
    blocked.append(tup(x,z,r,b)+',')

# Each of the four countryside palettes is a shared asset. Keep open road corridors.
palettes=[('567541','749248'),('648449','86a34a'),('758149','a4a550'),('8f774b','b69252')]
for i,(grass,light) in enumerate(palettes):
    for u in range(-64,64,8):
        for v in range(-64,64,8):
            panel(grass,u,v,u+8,v+8,-.068)
    for k in range(340):
        x,z=rng.uniform(-63,63),rng.uniform(-63,63)
        if min(abs(x),abs(z))<4: continue
        for j in range(5):
            a=j*pi*.4
            w,h=.12,rng.uniform(.18,.54)
            p=[(x-w*sin(a),-.07,z+w*cos(a)),(x+w*sin(a),-.07,z-w*cos(a)),(x+h*cos(a),h,z+h*sin(a))]
            face(light,*p)
            face(light,*reversed(p))
    register('country-'+str(i))
# Half-road assets meet at chunk centres. Roads sit below bridge decks.
for length in (64,35):
    panel('9b744b',-2.58,0,2.58,length,-.036)
    for j in range(length):
        panel('bc9867',-2.26-rng.random()*.33,j,2.26+rng.random()*.33,j+1,-.031)
        for k in (-1,1):
            panel('ad8454',k*1.39-.095,j,k*1.39+.095,j+1,-.028)
    register('track-'+str(length))
# Reusable low bridges with carved edge posts.
for width in (8,12,16):
    for i in range(width*3+6):
        box([wood,'ac7342','a46032'][i%3],0,.008,-width/2-1+(i+.5)/3,6,.15,.319)
    for s in [-1,1]:
        for j in range(5):
            z=(j/4-.5)*width
            box(dark,s*2.9,.33,z,.205,1.3,.205)
            lathe(gold,s*2.9,.96,z,[(0,.18),(.19,.03)],8)
        box(wood,s*2.9,.79,0,.16,.14,width+.4)
    register('crossing-'+str(width))
# Chiang Mai brick wall sections and octagonal corner bastions.
box('7b402a',0,1.56,0,27,3.25,1.32)
for k in range(7):
    for j in range(18):
        x=-12.75+j*1.5
        box(rng.choice(['ac5434','99432a','ba6242','aa5d39']),x,.25+.434*k,0,1.484,.421,1.375)
for i in range(17):
    box('9d5034',-12.8+i*1.6,3.5,0,.91,.82,1.38)
box('d18c54',0,3.112,0,27,.132,1.52)
register('lanna-wall','sight_boxes: [(0.,0.,0.,27.,4.,1.5)], ')
lathe('a95533',0,-.14,0,[(0,3.5),(4.1,2.87),(4.33,3.05)],12)
for k in range(12):
    y=k*.35
    lathe('743b2e',0,y,0,[(0,3.51-y*.15),(.052,3.52-y*.15)],12)
    a=k*pi/6
    lathe('b55c39',2.6*cos(a),4.18,2.6*sin(a),[(0,.54),(.83,.51)],6)
register('lanna-corner','sight_boxes: [(0.,0.,0.,6.,5.,6.)], ')
# Gatehouse
for side in [-1,1]:
    box('97462e',side*3.16,2.2,0,1.28,4.55,2.47)
    box(gold,side*3.16,4,0,1.47,.16,2.66)
box(dark,0,4.5,0,8.9,.68,2.67)
for k in range(3):
    for side in [-1,1]:
        box('9d3426',0,5.09+k*.66,side*(1.15-.18*k),10.4-1.55*k,.183,2.55-.36*k,pitch=.43*side)
        box('ebaa49',0,4.61+k*.75,side*(2.26-.34*k),10.48-1.55*k,.156,.15)
        lathe(gold,side*(4.85-.72*k),5.51+k*.61,0,[(0,.17),(.94,.02)],7)
register('lanna-gate','sight_boxes: [(0.,4.,0.,10.,4.,5.)], ')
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
for i in range(9):
    lathe('b96b38',0,6+.58*i,0,[(0,2.86-i*.27),(.21,2.91-i*.27),(.61,2.48-i*.26)],8)
lathe(gold,0,11,0,[(0,.67),(.53,.47),(2.93,.02)],12)
register('brick-prang','sight_boxes: [(0.,0.,0.,8.,7.,8.),(0.,6.,0.,5.,8.,5.)], ')
# Luang Prabang. The square frustum uses the exact height function of the shared navigation model.
for s in [-1,1]:
    for d in range(8):
        a,b=22-2*d,20-2*d
        for k in range(16):
            def pt(r,t):
                return (s*r*(t/8-1),(22-r)*.625,s*r)
            part=[pt(a,k),pt(a,k+1),pt(b,k+1),pt(b,k)]
            for ring in [part,[(z,y,-x) for x,y,z in part]]:
                face(rng.choice(['637d38','62803e','6d8a45']),*ring)
    for j in range(40):
        box('cfaa7c',0,10-j*.25-.14,s*(6.2+j*.4),3.4,.29,.402)
    for x in [-1.82,1.82]:
        box('a1422d',x,5.23,s*14,.32,1.16,hypot(16,10),pitch=s*atan(.625))
        box(gold,x,5.84,s*14,.39,.09,hypot(16,10),pitch=s*atan(.625))
        for d in range(0,17,4):
            lathe(gold,x,10.78-d*.625,s*(6+d),[(0,.2),(.14,.24),(.32,.11),(.54,0)],8)
panel('ccaa7b',-6,-6,6,6,10)
register('phousi')
# Atlas and rotating minimap are baked from the same roads, buildings and water as the world.
pad=96
mini=Image.new('RGB',(896+pad*2,1408+pad*2),'#354736')
md=ImageDraw.Draw(mini)
def xy(x,z): return round(x+576+pad),round(z+832+pad)
def rect(x,z,r,b,c): md.rectangle([xy(x,z),xy(r,b)],fill='#'+c)
def dot(x,z,r,c): md.ellipse([xy(x-r,z-r),xy(x+r,z+r)],fill='#'+c)
town_grass={}
for x in range(-4,3):
    for z in range(-6,5):
        X,Z=x*128,z*128
        key=cities.get((x,z))
        biome=3 if x<=-3 and z<=-4 else (1 if z>0 else (2 if z<-3 else 0))
        rect(X-64,Z-64,X+64,Z+64,['547445','59804a','717945','a78053'][biome])
        if key and key!='bangkok':
            town_grass[key]=palettes[biome][0]
        if not key: place('country-'+str(biome),X,Z)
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
    for a,b in zip(route,route[1:]):
        for p,q in [(a,b),(b,a)]:
            if (p,q) in edges: continue
            edges.add((p,q))
            x,z=p[0]*128,p[1]*128
            u,v=q[0]-p[0],q[1]-p[1]
            inset=29 if (x,z)==(0,0) else 0
            place('track-'+str(64-inset),x+u*inset,z+v*inset,0,{(1,0):pi/2,(-1,0):-pi/2,(0,1):0,(0,-1):pi}[(u,v)])
            md.line([xy(x,z),xy(x+64*u,z+64*v)],fill='#c0a370',width=5)
# Preserve hand-authored Bangkok.
def strip(data):
    return re.sub(r' *// BEGIN REGION .*?// END REGION\n','',data,flags=re.S)
world=strip((defs/'world.ron').read_text())
world=re.sub('        \\(id: "grove_.*?\n','',world)
for x,z,r,b,c in [(-9,-28,9,28,'b09773'),(-34,-28,-18,28,'baaa85'),(12,-29,31,29,'be9e71'),(34,-45,52,45,'337982'),(33,-1,53,1,'b87b4e'),(-11,39,7,51,'be906b')]:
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
        elif kind in ('temple','brick-prang','chedi','bell_pavilion'): dot(X+x,Z+z,4,'ffd36a')
        elif r>2: rect(X+x-r,Z+z-r,X+x+r,Z+z+r,'864531')
    # Tiled centre, radial lanes and narrow verges.
    panel(town_grass[key],-64,-64,64,64,-.068)
    panel('bc9463',-27,-26,27,26,-.018)
    rect(X-27,Z-26,X+27,Z+26,'b19360')
    for j in range(-8,8):
        for s in [-1,1]:
            panel('dcc293',j*3,s*3,j*3+2.91,s*3+.23,-.01)
            panel('dcc293',s*3,j*3,s*3+.23,j*3+2.91,-.009)
    def barrier(l,t,r,b,c='337e87'):
        blocked_rect(X+l,Z+t,X+r,Z+b)
        rect(X+l,Z+t,X+r,Z+b,c)
    def river(x,z,length,width,vertical,bridge=True):
        def pos(u,v):
            return (x+u,z+v) if vertical else (x+v,z+u)
        a=length/2; w=width/2
        l,t=pos(-w,-a);r,b=pos(w,a)
        panel('358681',l,t,r,b,.006)
        for j in range(int(length*1.4)):
            u,v=rng.uniform(-w+.3,w-.3),rng.uniform(-a+.5,a-.5)
            panel('6db3a1',*pos(u-.034,v-.43),*pos(u+.034,v+.43),.014)
        for s in [-1,1]:
            for i in range(int(length/2)):
                u=s*w
                l1,t1=pos(u,-a+i*2); r1,b1=pos(u+.27,-a+i*2+1.98)
                panel('c79c6a',l1,t1,r1,b1,.021)
        if bridge:
            barrier(l,t,*pos(w,-2.51))
            barrier(*pos(-w,2.51),r,b)
            obj('crossing-'+str(width),x,z,0,pi/2 if vertical else 0)
            rect(X+l if vertical else X+x-2,Z+z-2 if vertical else Z+t,X+r if vertical else X+x+2,Z+z+2 if vertical else Z+b,'cd9848')
        else: barrier(l,t,r,b)
    def homes(points):
        for i,(x,z) in enumerate(points):
            yaw=0 if z<0 else pi
            obj(['teak_home','canal_stilt_house'][i%2],x,z,4.35,yaw)
    if key in ('chiang-mai','ayutthaya'):
        width=8 if key=='chiang-mai' else 12
        for side in [-1,1]:
            river(0,side*37,74+width,width,False)
            river(side*37,0,74-width,width,True)
        if key=='chiang-mai':
            for s in [-1,1]:
                obj('lanna-gate',0,30*s)
                obj('lanna-gate',30*s,0,0,pi/2)
                for t in [-1,1]:
                    obj('court_lamp',3.8*t,42*s,.45,-t*1.57)
                    obj('tree',11*t,44*s,.9)
                    obj('lanna-wall',16.5*t,30*s)
                    obj('lanna-wall',30*s,16.5*t,0,pi/2)
                    obj('lanna-corner',30*s,30*t,3.4)
                    a,b=sorted([t*2.37,t*30])
                    barrier(a,30*s-1,b,30*s+1,'923926')
                    barrier(30*s-1,a,30*s+1,b,'923926')
            obj('temple',-11,-10,5.65)
            obj('chedi',12,-12,3.26)
            homes([(-20,16),(-10,16),(10,16),(20,16),(21,-14)])
        else:
            for x,z in [(-13,-10),(13,-10),(-13,12),(13,12)]: obj('brick-prang',x,z,4.65)
            homes([(-22,-22),(22,-22),(22,22),(-22,22)])
    if key=='luang-prabang':
        river(-35,0,116,16,True)
        river(34,0,108,8,True)
        hills.append(f'(center: {tup(X,Z-11)}, radius: 22., summit: 6., height: 10.),')
        obj('phousi',0,-11)
        rect(X-22,Z-33,X+22,Z+11,'6c8738')
        obj('chedi',0,-11,3.1,0,10)
        obj('temple',-14,22,5.5)
        homes([(11,20),(22,20),(-13,-43),(11,-43)])
    if key=='bagan':
        river(-42,0,115,12,True)
        for i,(x,z) in enumerate([(-11,-10),(11,-10),(-16,11),(17,13),(32,-29),(-23,-28),(44,21),(-16,33),(20,38),(-14,-46),(8,-45)]):
            obj('brick-prang' if i%3!=2 else 'chedi',x,z,4.7)
    if key=='sukhothai':
        for s in [-1,1]:
            for t in [-1,1]:
                river(s*17,t*18,19,12,False,False)
                obj('chedi',s*7,t*8,3.1)
        obj('brick-prang',0,-16,4.5)
        homes([(-33,14),(33,14)])
    if key=='lamphun':
        river(29,0,106,8,True)
        obj('chedi',-7,-7,3.2)
        obj('temple',9,-9,5.3)
        homes([(-19,-15),(-20,13),(-9,13),(9,13),(20,13)])
        for x in [-34,-26,38]:
            for z in [-24,-12,12,24]: obj('tree',x,z,1)
    if key=='chiang-rai':
        river(0,-31,110,12,False)
        obj('temple',0,-11,5.5)
        for s in [-1,1]:
            obj('bell_pavilion',s*14,-10,3)
            obj('chedi',s*22,-10,3)
        homes([(-20,16),(-10,16),(10,16),(20,16)])
    if key=='sipsongbana':
        river(19,0,116,16,True)
        homes([(-19,-15),(-9,-15),(-19,12),(-9,12),(36,12),(36,-12)])
        obj('chedi',-12,-31,3.3)
        obj('temple',-25,-31,5.6)
        for z in range(-44,45,9): obj('small_palm',-33,z,1)
    if key=='hatyai':
        river(-27,0,104,8,True)
        for s in [-1,1]:
            for j in range(5): obj(['market_stall','saffron_stall','herb_stall'][j%3],s*9,-18+j*8,3.6,-s*pi/2)
            for z in range(-23,25,6): obj('palm',18*s,z,.81)
        homes([(-10,28),(10,28)])
    for s in [-1,1]:
        for t in [-1,1]:
            if key=='luang-prabang':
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

# A north-up route chart. City names are live UI controls in the game.
from atlas import draw_atlas
atlas=draw_atlas(towns,roads)
mini.save(assets/'ui/region.png')
atlas.save(assets/'ui/routes.png')

def section(name,lines):
    return '    // BEGIN REGION '+name+'\n'+''.join('        '+line+'\n' for line in lines)+'    // END REGION\n'
world=world.replace('    blocked: [(33.55,-45.4,52.45,-1.01),(33.55,1.01,52.45,45.4)],','    blocked: [\n        (33.55,-45.4,52.45,-1.01),(33.55,1.01,52.45,45.4),\n    ],')
for name,lines in [('districts',districts),('blocked',blocked),('objects',objects)]:
    a=world.index('    ],',world.index('    '+name+': ['))
    world=world[:a]+section(name,lines)+world[a:]
world=world.replace('    districts: [',section('hills',['hills: [',*hills,'],'])+'    districts: [')
(defs/'world.ron').write_text(world)
prefab=strip((defs/'prefabs.ron').read_text())
(defs/'prefabs.ron').write_text(prefab.replace('[\n','[\n'+section('prefabs',prefabs),1))
