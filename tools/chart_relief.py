"""Project static model geometry into the map. Interactive overlays stay live in Bevy."""
from functools import lru_cache
from math import cos, sin, pi
import json
import re
from struct import unpack_from
from geometry import OUT

ISLETS = {'coral-stack','coral-skerry','gulf-saddle','gulf-ridge','sea-arch'}
ROCKS = ISLETS | {'karst-pillar','karst-arch','shan-crag-0','shan-crag-1'}
LANDMARKS = ROCKS | {'yo-yak','phousi-spire','khan-lotus-hall','kolae-indigo','kolae-jade','anchovy-rack','dawn-prang','dawn-satellite','kuang-gold','popa-spire',
                     'ochre-ivory-hall','ochre-red-terraces','sun-terraces','royal-bell','brick-prang','lotus-spire',
                     'kok-pagoda','suthep-chedi','chedi','rice-hearth','bell_pavilion','kiln'}
PALMS = {'palm','small_palm','sugar-fan','banana-clump'}
DRY = {'dry-canopy','dry-thorn','tamarind','wood-tamarind'}
TREES = PALMS | DRY | {'champa','tree','ridge-evergreen','hill-laurel','river-shade','longan','paper-mulberry',
                      'grove-teak','bamboo','tidal-mangrove'}


@lru_cache(maxsize=32)
def relief(model):
    # geometry.save writes interleaved position, normal and linear colour.
    data = (OUT/(model+'.glb')).read_bytes()
    end = 20+unpack_from('<I',data,12)[0]
    doc = json.loads(data[20:end])
    start = end+8
    pos = doc['accessors'][0]
    view = doc['bufferViews'][pos['bufferView']]
    assert view['byteStride']==40
    offset = start+view.get('byteOffset',0)
    verts = [unpack_from('<10f',data,offset+40*i) for i in range(pos['count'])]
    acc = doc['accessors'][3]
    offset = start+doc['bufferViews'][acc['bufferView']]['byteOffset']
    ids = unpack_from('<'+str(acc['count'])+('H' if acc['componentType']==5123 else 'I'),data,offset)
    triangles = []
    for i in range(0,len(ids),3):
        a,b,c = (verts[j] for j in ids[i:i+3])
        y = (a[1]+b[1]+c[1])/3
        if y<.09 or a[4]+b[4]+c[4]<.1:
            continue
        # Keep the green of tree crowns distinct from the pale shoreline.
        if model in ROCKS:
            if a[7]>a[6]*1.16:
                color = '#89a64c' if y>pos['max'][1]*.75 else '#4b783d'
            else:
                color = '#88765b' if y>1.5 else '#d9c587'
        else:
            color = tuple(min(255,round(38+227*v**.45)) for v in a[6:9])
        triangles.append((y,color,tuple((v[0],v[2]) for v in (a,b,c))))
    return sorted(triangles,key=lambda t:t[0])


def project(draw,xy,kind,x,z,yaw):
    # The empty jetty supplies its permanent planks without fish or a raised flag.
    model = 'jetty-empty' if kind.startswith('jetty-') else kind.replace('bell_pavilion','bell-pavilion')
    u,v = cos(yaw),sin(yaw)
    for _,color,triangle in relief(model):
        draw.polygon([xy(x+u*dx+v*dz,z-v*dx+u*dz) for dx,dz in triangle],color)


def canopy(draw,i,j,kind):
    if kind in PALMS or kind=='bamboo':
        r = 6 if kind=='palm' else 4
        for k in range(7):
            a = k*2*pi/7 + .31*(i+j)
            x,y = i+round(r*cos(a)),j+round(r*sin(a))
            draw.line((i+1,j+1,x+1,y+1),'#354c31',2)
            draw.line((i,j,x,y),'#608a38' if k%2 else '#86a747',2)
        draw.point((i,j),'#d4cb67')
        return
    r = 4 if kind in ('hill-laurel','wood-pine','dry-thorn') else 5
    dark,mid,light = ('#5f572a','#958a3d','#d7c165') if kind in DRY else (
        ('#1e4938','#31674b','#75a75a') if kind in ('river-shade','ridge-evergreen','hill-laurel','wood-pine')
        else ('#2b502d','#538239','#a3b954'))
    draw.ellipse((i-r+1,j-r+2,i+r+1,j+r+2),'#344f33')
    draw.ellipse((i-r,j-r,i+r,j+r),dark,'#284531')
    draw.ellipse((i-r+1,j-r+1,i+r-2,j+r-3),mid)
    draw.arc((i-r+2,j-r+2,i+r-2,j+r-2),195,305,light)
    if kind=='champa':
        for dx,dy in [(-2,-1),(2,-2),(1,2)]:
            draw.point((i+dx,j+dy),'#fff1b3')


def plot(chart,lines):
    # Read the final placements, after settlement builders prune or replace trees.
    trees = []
    for line in lines:
        match = re.search(r'prefab: "([^"]+)"',line)
        if not match:
            continue
        kind = match[1]
        tree = kind in TREES or kind.startswith('wood-')
        if not tree and kind not in LANDMARKS and not kind.startswith('jetty-'):
            continue
        location = re.search(r'position: \(([^,]+),[^,]+,([^)]+)\)',line)
        x,z = float(location[1]),float(location[2])
        if tree:
            trees.append((*chart.xy(x,z),kind))
        else:
            yaw = re.search(r'yaw: ([-.\d]+)',line)
            project(chart.draw,chart.xy,kind,x,z,float(yaw[1]) if yaw else 0)
    for i,j,kind in sorted(trees,key=lambda p:p[1]):
        canopy(chart.draw,i,j,kind)
