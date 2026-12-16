"""Countryside between settlements. Keep placement independent of city random streams."""
from math import cos, sin
from random import Random
import re
from PIL import Image, ImageDraw
from carvers import branch, low_tree, tree_sight
from geometry import OUT, face, foliage, lathe

# Species, display, position, bark, three canopy colours, tree height.
GROVES = [
    ('tamarind','Tamarind',-9,-205,'965031','476f30 78a33f abbf50',4),
    ('rain','Rain Tree',9,-238,'9b6841','285840 488346 86af46',5),
    ('old_teak','Old Teak',-137,-347,'b88241','416637 66893a a9aa43',6),
    ('pine','Khasi Pine',-186,-503,'e2af6f','1c4844 30624b 508b60',6),
    ('padauk','Padauk',9,179,'b44726','536633 a5a034 f6c544',5),
    ('ironwood','Ironwood',-137,302,'683a35','214539 386447 61944f',6),
    ('agarwood','Agarwood',-9,220,'844345','275048 467951 89ae5f',5),
    ('spirit','Spirit Fig',26,-521,'884f91','434774 825580 d28b9c',7),
]


def canopy(key, bark, colors, height):
    rng = Random(key)
    lathe(bark,0,-.1,0,[(0,.64),(.65,.36),(height*.56,.28),(height,.09)],9)
    for i in range(7):
        x,z=cos(i*2.4),sin(i*2.4)
        branch((0,.84,0),(.94*x,.02,.94*z),.26,bark)
    if key=='pine':
        for i in range(4):
            lathe(colors[min(i,2)],0,1.7+i*1.1,0,[(0,1.65-.24*i),(2.3,.03)],9)
        return
    for i in range(10):
        r=(1.65 if key in ('rain','spirit') else 1.27)*rng.uniform(.8,1.15)
        x,z=r*cos(i*2.4),r*sin(i*2.4)
        y=height*(.65+i*.038)
        branch((0,y-1.55,0),(x,y,z),.18,bark)
        foliage(rng,x,y,z,r*.91,colors[i//4])
        foliage(rng,x,y+.5,z,r*.68,colors[min(2,1+i//4)])
        if key=='spirit':
            lathe('956577',x,.01,z,[(0,.06),(y,.035)],5)
        if key in ('tamarind','padauk'):
            for j in range(4):
                lathe('c4702d' if key=='tamarind' else 'ffe16e',x+.7*cos(j*1.6),y-.69,z+.7*sin(j*1.6),[(0,.04),(.24,.11)],5)
    foliage(rng,0,height,0,1.44,colors[2])


def icon(key, bark):
    image=Image.new('RGBA',(32,32))
    d=ImageDraw.Draw(image)
    for x,y in [(2,16),(11,21),(4,23)]:
        d.polygon([(x,y-4),(x+12,y-12),(x+18,y-11),(x+19,y-4),(x+7,y+4)],'#'+bark,'#251c21')
        d.line((x+7,y-3,x+16,y-9),'#dfab74',2)
        d.ellipse((x,y-5,x+9,y+5),'#f4c78b','#321e22')
        d.ellipse((x+2,y-3,x+7,y+3),outline='#'+bark)
    image.save(OUT.parent/'ui'/f'{key}-log.png')


def ridge(radius, top, height):
    # Every triangle lies on a face of the server's square hill height function.
    rng=Random(radius)
    for side in [-1,1]:
        for i in range(8):
            for j in range(16):
                def pt(k,t):
                    r=radius-(radius-top)*k/8
                    return side*r*(t/8-1),height*k/8,side*r
                quad=[pt(i,j),pt(i,j+1),pt(i+1,j+1),pt(i+1,j)]
                for points in (quad,[(z,y,-x) for x,y,z in quad]):
                    palette=['536c3f','607540','567646'] if i<5 else ['79785a','83815a','75824e']
                    face(rng.choice(palette),*points)
    face('8a994e',(-top,height,-top),(-top,height,top),(top,height,top),(top,height,-top))


def build(objects, districts, hills, place, register, rect, dot, tup):
    rng=Random(184)
    occupied=[]
    for obj in objects:
        m=re.search(r'position: \(([^,]+),[^,]+,([^)]+)\).*?collision_radius: ([\d.]+)',obj)
        if m and float(m[3])>0:
            occupied.append(tuple(map(float,m.groups())))

    def clear(x,z,w,d):
        return all(abs(x-a)>w+r or abs(z-b)>d+r for a,b,r in occupied)

    for key,name,x,z,bark,palette,h in GROVES:
        model='wood-'+key
        low_tree(model,bark,palette.split(),.36)
        canopy(key,bark,palette.split(),h)
        width=7.0 if key in ('rain','spirit') else (3.3 if key=='pine' else 5.4)
        register(model, tree_sight(model,h,width)+f'depleted_model: Some("models/grove-teak-stump.glb"), pick_size: Some({tup(1.7,h,1.7)}), ')
        if key!='old_teak':
            icon(key,bark)
        # Orient the clearing along its road, keeping a broad shoulder.
        horizontal=abs(z+512)<12
        for i,(u,v) in enumerate([(-5,0),(0,3),(5,0),(0,-2)]):
            a,b=(x+u,z+v) if horizontal else (x+v,z+u)
            if not clear(a,b,1.4,1.4):
                raise ValueError(f"Obstructed {name} station at {(a,b)}")
            if i==3:
                label,kind,action,extra='Trail Hearth','grove-embers','burn_'+key,''
            else:
                label,kind,action,extra=name,model,'cut_'+key,'alternatives: ["borrow_hatchet"], '
            objects.append(f'(id: "trail_{key}_{i}", name: "{label}", prefab: "{kind}", position: {tup(a,0,b)}, yaw: {i*1.4}, {extra}interaction: Some("{action}"), collision_radius: 0.9),')
            occupied.append((a,b,1.7))
            dot(a,b,2,'508145' if i<3 else 'ffdc57')

    # Flood plain mosaics, including the narrow seam at Bangkok's north gate.
    for x0,z0,n,m in [(-19,-64,2,1),(19,-64,2,1),(-18,-225,2,5),(18,-220,2,5),
                       (-40,-269,3,2),(-42,-243,3,2),(-147,-320,2,3),(18,87,2,4),(-18,87,2,4)]:
        for i in range(n):
            for j in range(m):
                x=x0+(i-(n-1)/2)*13
                z=z0+(j-(m-1)/2)*11
                if not clear(x,z,6.1,5.1):
                    continue
                ripe=rng.random()<.47
                place('golden-paddy' if ripe else 'green-paddy',x,z)
                rect(x-6,z-5,x+6,z+5,'d5b344' if ripe else '95af47')
                occupied.append((x,z,5.5))

    for r,top,h in [(16,4,10),(11,3,6)]:
        ridge(r,top,h)
        model='hillside-'+str(r)
        register(model)
        for X,Z in [(-256,-640),(-128,-512),(0,-512),(-128,-384),(-384,-640)]:
            for sx,sz in [(-1,-1),(1,1),(-1,1),(1,-1)]:
                for _ in range(20):
                    x=X+sx*rng.randint(8+r,61-r)
                    z=Z+sz*rng.randint(8+r,61-r)
                    if clear(x,z,r,r):
                        break
                else:
                    continue
                place(model,x,z)
                hills.append(f'(center: {tup(x,z)}, radius: {r}., summit: {top}., height: {h}.),')
                occupied.append((x,z,r))
                for k,color in enumerate(['48613c','657843','7a8a4e','969650']):
                    b=r-k*(r-top)/3
                    rect(x-b,z-b,x+b,z+b,color)
                for angle in range(7):
                    dx,dz=r*.75*cos(angle*2.4),r*.75*sin(angle*2.4)
                    y=h*(r-max(abs(dx),abs(dz)))/(r-top)
                    place('tree',x+dx,z+dz,.72,angle,y-.12)
                    dot(x+dx,z+dz,2,'385736')

    # Clumped understory and emergent palms frame the gaps between authored scenes.
    for X,Z in [(0,128),(0,256),(-128,256),(-128,384),(-128,-512),(0,-512),(-256,-640)]:
        for _ in range(36):
            u,v=rng.choice([-1,1])*rng.uniform(12,56),rng.choice([-1,1])*rng.uniform(12,56)
            for j in range(5):
                a,b=u+rng.uniform(-5,5),v+rng.uniform(-5,5)
                x,z=X+a,Z+b
                if (X,Z)==(0,128) and abs(b)<18 or (X,Z)==(0,256) and abs(b)<22:
                    continue
                if (X,Z)==(-128,384) and abs(b)<30:
                    continue
                if not clear(x,z,1.7,1.7):
                    continue
                kind=rng.choice(['palm','small_palm','banana-clump','tree'] if Z>0 else ['tree','banana-clump'])
                place(kind,x,z,.69,rng.uniform(0,6.28))
                occupied.append((x,z,.69))
                dot(x,z,2,'385736')
    for key,name,x,z in [('paddies','Tamarind Fields',0,-205),('rainforest','Padauk Forest',0,179),('highlands','Khasi Pass',-186,-512)]:
        districts.insert(0,f'(id: "{key}", name: "{name}", bounds: {tup(x-18,z-13,x+18,z+13)}, entry: {tup(x,z)}),')
