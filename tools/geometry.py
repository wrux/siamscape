"""Shared geometry and vertex-painted GLB export."""
from math import sin, cos, pi, hypot, atan2
from pathlib import Path
import json, struct, subprocess, tempfile
from functools import cache
from surfaces import apply_surface

OUT = Path(__file__).resolve().parents[1] / 'assets/models'
wood, dark, rim, gold = '884c2a','512e23','ad7040','e3a841'
verts = []

def face(color, *points):
    rgb = tuple((v/255)**2.2 for v in bytes.fromhex(color))
    for index in range(2,len(points)):
        a,b,c = points[0],points[index-1],points[index]
        x,y,z = [u-v for u,v in zip(b,a)]
        i,j,k = [u-v for u,v in zip(c,a)]
        n = (y*k-z*j,z*i-x*k,x*j-y*i)
        length = hypot(*n)
        if length < 1e-10:
            continue
        normal = tuple(v/length for v in n)
        for p in (a,b,c):
            verts.append((*p,*normal,*rgb,1.0))

def painted_face(palette, *points):
    """Interpolate a world-space colour field across adjacent triangles."""
    start=len(verts)
    face('ffffff',*points)
    for i in range(start,len(verts)):
        v=verts[i]
        rgb=tuple((n/255)**2.2 for n in palette(v[0],v[2]))
        verts[i]=(*v[:6],*rgb,1.)

def box(color,x,y,z,w,h,d,roll=0,pitch=0):
    points=[]
    for i in range(8):
        u,v,t = w*((i&1)-.5),h*(((i>>1)&1)-.5),d*(((i>>2)&1)-.5)
        u,v = u*cos(roll)-v*sin(roll),u*sin(roll)+v*cos(roll)
        points.append((x+u,y+v*cos(pitch)-t*sin(pitch),z+t*cos(pitch)+v*sin(pitch)))
    for ids in [(0,2,3,1),(4,5,7,6),(0,4,6,2),(1,3,7,5),(2,6,7,3),(0,1,5,4)]:
        face(color,*(points[i] for i in ids))

def lathe(color,x,y,z,profile,sides=10):
    last=None
    for height,r in profile:
        ring=[(x+r*cos(i*2*pi/sides),y+height,z+r*sin(i*2*pi/sides)) for i in range(sides)]
        for i in range(sides):
            if last:
                face(color,last[i-1],ring[i-1],ring[i],last[i])
            else:
                face(color,(x,y+height,z),ring[i-1],ring[i])
        last=ring
    for i in range(sides):
        face(color,(x,y+height,z),ring[i],ring[i-1])

def save_with_cutaway(name, ceiling):
    # Preserve whole triangles below the sight line, including counters and steps.
    low = [v for i in range(0,len(verts),3)
           if max(p[1] for p in verts[i:i+3]) <= ceiling
           for v in verts[i:i+3]]
    save(name)
    verts.extend(low)
    save(name+'-low')

@cache
def baker():
    src = Path(__file__).resolve().with_name('shade.rs')
    binary = OUT.parents[1]/'target'/'model-shade'
    binary.parent.mkdir(exist_ok=True)
    if not binary.exists() or src.stat().st_mtime_ns > binary.stat().st_mtime_ns:
        with tempfile.TemporaryDirectory(dir=binary.parent) as tmp:
            exe = Path(tmp)/'shade'
            subprocess.run(['rustc','--edition=2021','-O',src,'-o',exe],check=True)
            exe.replace(binary)
    return binary

def finish(name):
    # Average distinct normals across shallow creases. Leave corners, caps
    # and the two sides of a leaf separate, even when positions coincide.
    normals = {}
    for v in verts:
        normals.setdefault(v[:3],set()).add(v[3:6])
    # Flat roads and waterways share edges. Baking each section independently
    # shades coincident ends differently, leaving a stripe across the join.
    if name.startswith(('track-','lower-phraya-','western-canal-')) or name in ('wat-plaza','market-stonework','water-glints','meadow','quay-paving'):
        visibility = [1.] * len(verts)
    else:
        xyz = b''.join(struct.pack('<3f',*v[:3]) for v in verts)
        light = subprocess.check_output([baker()],input=xyz)
        visibility = struct.unpack(f'<{len(verts)}f',light)
    unique, ids, cache_normals = {}, [], {}
    for v,light in zip(verts,visibility):
        key = v[:6]
        if key not in cache_normals:
            a,b,c = v[3:6]
            near = sorted((x,y,z) for x,y,z in normals[v[:3]] if x*a+y*b+z*c>.49)
            total = tuple(map(sum,zip(*near)))
            length = hypot(*total)
            cache_normals[key] = tuple(round(x/length,6) for x in total)
        vertex = (*v[:3],*cache_normals[key],*(x*light for x in v[6:9]),1.)
        ids.append(unique.setdefault(vertex,len(unique)))
    return list(unique), ids

def save(name, *, glow_from=None):
    if not verts:
        raise ValueError(f"{name}: refusing to export an empty mesh. Check the cutaway height.")
    points,ids = finish(name)
    data=b''.join(struct.pack('<10f',*v) for v in points)
    small=len(points)<65535
    indices=struct.pack(f'<{len(ids)}'+('H' if small else 'I'),*ids)
    blob=data+indices
    accessors=[dict(bufferView=0,byteOffset=o,componentType=5126,count=len(points),type=t)
               for o,t in [(0,'VEC3'),(12,'VEC3'),(24,'VEC4')]]
    accessors.append(dict(bufferView=1,componentType=5123 if small else 5125,count=len(ids),type='SCALAR'))
    axes=list(zip(*points))[:3]
    accessors[0].update(min=list(map(min,axes)),max=list(map(max,axes)))
    doc=dict(asset=dict(version='2.0'),scene=0,scenes=[dict(nodes=[0])],
             nodes=[dict(mesh=0,name=name)],buffers=[dict(byteLength=len(blob))],
             bufferViews=[dict(buffer=0,byteLength=len(data),byteStride=40,target=34962),
                          dict(buffer=0,byteOffset=len(data),byteLength=len(indices),target=34963)],
             accessors=accessors,materials=[dict(pbrMetallicRoughness=dict(metallicFactor=0,roughnessFactor=.84))],
             meshes=[dict(primitives=[dict(attributes=dict(POSITION=0,NORMAL=1,COLOR_0=2),indices=3,material=0)])])
    blob=apply_surface(name,doc,blob,points)
    # The trailing triangles can emit warm light without brightening the
    # surrounding painted model. Both primitives share the same vertex data.
    if glow_from is not None:
        assert 0 < glow_from < len(ids) and glow_from % 3 == 0
        accessors[3]['count'] = glow_from
        accessors.append(dict(accessors[3],count=len(ids)-glow_from,
                              byteOffset=glow_from*(2 if small else 4)))
        doc['materials'].append(dict(emissiveFactor=[1.,.48,.06],
                                     pbrMetallicRoughness=dict(metallicFactor=0)))
        doc['meshes'][0]['primitives'].append(dict(
            attributes=dict(POSITION=0,NORMAL=1,COLOR_0=2),
            indices=len(accessors)-1,material=1))
    header=json.dumps(doc).encode()
    header+=b' '*(-len(header)%4)
    blob+=bytes(-len(blob)%4)
    (OUT/(name+'.glb')).write_bytes(struct.pack('<4sIII4s',b'glTF',2,28+len(header)+len(blob),len(header),b'JSON')+header+struct.pack('<I4s',len(blob),b'BIN\0')+blob)
    verts.clear()


def lamp(x,y,z,scale):
    """Lacquered paper shade, tied ribs, brass collars and tassel."""
    def piece(color,profile):
        lathe(color,x,y,z,[(h*scale,r*scale) for h,r in profile],14)
    piece('cc4626',[(-.39,.16),(-.27,.29),(-.1,.35),(.1,.35),(.27,.29),(.39,.16)])
    for s in [-1,1]:
        piece(gold,[(s*.39-.044,.204),(s*.39+.044,.204)])
        piece('832b20',[(s*.221-.013,.321),(s*.221+.013,.321)])
    piece('ffe198',[(-.041,.355),(.041,.355)])
    piece('b3341d',[(-.648,.06),(-.46,.021),(-.405,.05)])


# A spreading crown with faceted leaf clusters and small flowers.
def foliage(rng,x,y,z,r,color,sides=8):
    rings=[]
    for v,width in [(-.54,.23),(-.22,.86),(.08,1),(.48,.64),(.65,.12)]:
        ring=[]
        for i in range(sides):
            a=i*2*pi/sides
            k=width*r*rng.uniform(.86,1.14)
            ring.append((x+cos(a)*k,y+r*(v+rng.uniform(-.07,.07)),z+sin(a)*k))
        rings.append(ring)
    for i in range(sides):
        face(color,(x,y+.71*r,z),rings[-1][i],rings[-1][i-1])
        face(color,(x,y-.57*r,z),rings[0][i-1],rings[0][i])
        for a,b in zip(rings,rings[1:]):
            face(color,a[i-1],b[i-1],b[i],a[i])


def lower(name, ceiling, sight, register, extra=''):
    base = [v for i in range(0,len(verts),3) if max(p[1] for p in verts[i:i+3])<=ceiling
            for v in verts[i:i+3]]
    register(name,f'sight_boxes: [{sight}], cutaway_model: Some("models/{name}-low.glb"), '+extra)
    verts.extend(base)
    save(name+'-low')
