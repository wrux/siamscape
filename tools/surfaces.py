"""Small seamless material maps embedded in the scenery GLBs."""
from functools import cache
from math import sin, pi
from random import Random
import struct
import zlib

def chunk(kind, data):
    return struct.pack('>I',len(data))+kind+data+struct.pack('>I',zlib.crc32(kind+data))

@cache
def surface(wood):
    n=128
    rng=Random(85)
    # Periodic value noise at multiple scales keeps the joins invisible.
    grids=[[[rng.uniform(-1,1) for _ in range(k)] for _ in range(k)] for k in (4,8,16,32,64)]
    def noise(grid,x,y):
        k=len(grid)
        x,y=(x*k)%k,(y*k)%k
        a,b=int(x),int(y)
        tx,ty=x-a,y-b
        def row(j):
            line=grid[j%k]
            return line[a]*(1-tx)+line[(a+1)%k]*tx
        return row(b)*(1-ty)+row(b+1)*ty
    rows=bytearray()
    for j in range(n):
        rows.append(0)
        for i in range(n):
            u,v=i/n,j/n
            cloud=sum(noise(grid,u,v) for grid in grids)
            if wood:
                rings=sin(2*pi*(22*v+noise(grids[0],u,v)*.53))
                value=228+cloud*7+9*rings+13*noise(grids[1],u,8*v)
            else:
                value=230+cloud*11-(31 if rng.random()<.033 else 0)
            rows.append(max(0,min(255,round(value+rng.uniform(-6,6)))))
    return (b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',n,n,8,0,0,0,0))+
            chunk(b'IDAT',zlib.compress(rows))+chunk(b'IEND',b''))

def apply_surface(name,doc,blob,points):
    stone=name in ('orchard-court','market-stonework','wat-plaza','meadow','quay-paving','water-glints')
    regional=name.startswith(('plaza-','country-','track-','lanna-','karst-','coral-stack','coral-skerry','gulf-saddle','gulf-ridge','sea-arch','scale-court','ochre-','rose-court','rock-cut-','seam-','hillside-','doi-','field-lane','field-shelter','field-straw')) or name in ('phousi','brick-prang','bank-grass')
    if not name.startswith('crossing-') and not regional and not stone and name.removesuffix('-low') not in ('teak','river','orchard-kitchen','milk-press','plank-bridge','quay','weaving-table','training-mat'):
        return blob
    def uv(p):
        x,y,z,nx,ny,nz=p[:6]
        if name=='water-glints':
            return x/6,z/1.8
        if regional:
            if abs(ny)>.55:
                return x/4.7,z/4.7
            return (x if abs(nz)>.6 else z)/3,y/2.7
        if stone:
            return x/3.83,z/3.83
        if abs(ny)>.6:
            return (z/3,x/1.3) if name=='plank-bridge' else (x/3,z/1.3)
        return y/3,(x if abs(nz)>.6 else z)/1.3
    coords=b''.join(struct.pack('<ff',*uv(p)) for p in points)
    img=surface(not (stone or regional))
    blob+=bytes(-len(blob)%4)
    doc['bufferViews'].append(dict(buffer=0,byteOffset=len(blob),byteLength=len(coords),target=34962))
    doc['accessors'].append(dict(bufferView=2,componentType=5126,count=len(points),type='VEC2'))
    doc['meshes'][0]['primitives'][0]['attributes']['TEXCOORD_0']=4
    blob+=coords
    doc['bufferViews'].append(dict(buffer=0,byteOffset=len(blob),byteLength=len(img)))
    doc['images']=[dict(bufferView=3,mimeType='image/png')]
    doc['textures']=[dict(source=0)]
    doc['materials'][0]['pbrMetallicRoughness']['baseColorTexture']=dict(index=0)
    blob+=img
    doc['buffers'][0]['byteLength']=len(blob)
    return blob
