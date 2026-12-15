"""Original Siamscape UI components, painted at twice logical resolution."""
from pathlib import Path
from math import sin,cos,exp
from random import Random
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[1]/'assets/ui'
def save(im,name):
    im.save(OUT/('hud-'+name+'.png'), optimize=True)

def panel(name,w,h,parchment=False):
    rng=Random(132)
    w,h=2*w,2*h
    im=Image.new('RGBA',(w,h))
    d=ImageDraw.Draw(im)
    for i,c in enumerate(['#100e0d','#1e120b','#8e5c2e','#eabf73','#76522d','#2c1e14','#58432c','#795232','#50341d','#432817','#332115','#180f0b','#120f0e','#b58141','#66451e','#251709']):
        d.rounded_rectangle((i,i,w-i-1,h-i-1),max(1,20-i),c)
    pixels=im.load()
    for y in range(16,h-16):
        grain=sin(y*.53)*2+sin(y*.14)*3
        for x in range(16,w-16):
            edge=min(x-16,y-16,w-17-x,h-17-y)
            patina=rng.gauss(0,4)+grain*.45+sin(.048*x+.028*y)*1.9
            if parchment and y<282:
                v=patina-27*exp(-min(edge,282-y)/13)-9*(2*x/w-1)**2
                rgb=(235+v,216+v*1.1,175+v*1.4)
            else:
                v=patina+sin(y*.43+cos(x*.022))*2-11*exp(-edge/8)
                rgb=(51+v,35+v*.8,26+v*.7)
            pixels[x,y]=tuple(max(0,min(255,round(i))) for i in rgb)+(255,)
    if parchment:
        # Faint fibers and a ruled input strip
        for i in range(1600):
            x,y=rng.randrange(22,w-30),rng.randrange(22,274)
            d.line((x,y,x+rng.randrange(2,10),y+rng.randrange(-1,2)),rng.choice(('#ead6aa','#dec69b','#f0deb9')))
        for y,c in [(216,'#aa8558'),(217,'#fff0c2'),(278,'#744628'),(280,'#e6b86d'),(282,'#1b110e')]:
            d.line((22,y,w-23,y),c,width=2)
        for x in (28,w-29):
            d.polygon([(x-5,216),(x,211),(x+5,216),(x,221)],'#92592a')
    # Hammered studs, gold temple leaf corner plates and turquoise enamel.
    for x,s in ((11,1),(w-12,-1)):
        for y,t in ((11,1),(h-12,-1)):
            def leaf(points,c):
                d.polygon([(x+a*s,y+b*t) for a,b in points],c)
            for rev in (0,1):
                def mirror(points):
                    return [(b,a) if rev else (a,b) for a,b in points]
                leaf(mirror([(-6,-5),(55,-4),(41,1),(35,6),(19,5),(11,11),(-6,8)]),'#261509')
                leaf(mirror([(-4,-4),(49,-3),(38,0),(32,4),(18,3),(11,9),(-4,6)]),'#b47c3b')
                leaf(mirror([(2,-3),(41,-2),(25,0),(17,0),(10,6)]),'#ffe5a0')
                leaf(mirror([(9,2),(24,1),(17,3),(12,7)]),'#65341c')
            for r,c in [(10,'#190f0a'),(8,'#eba746'),(6,'#633b20'),(5,'#184946'),(3,'#3b9080')]:
                leaf([(0,-r),(r,0),(0,r),(-r,0)],c)
            d.point((x-1,y-2),'#fff5c6')
    for x in (8,w-9):
        for y in range(88,h-68,88):
            d.ellipse((x-4,y-4,x+4,y+4),'#201208')
            d.ellipse((x-3,y-3,x+2,y+2),'#a27139')
            d.line((x-2,y-2,x,y-2),'#ffe399')
    if name=='cabinet':
        # Fluted pillars and cast bronze bands lining the side panel.
        for x in (4,w-30):
            for i in range(25):
                v=round(54+56*sin(i*.14)+12*cos(i*1.55))
                d.line((x+i,90,x+i,h-17),(v+10,v,v-14))
            for y in [92,106,194,282,370,458,546,634,722,h-29]:
                for j,c in enumerate(('#1c1511','#37281a','#b09a76','#736049','#453729','#1a120d')):
                    d.line((x-1,y+j,x+25,y+j),c)
    save(im,name)

def button(name,w,h,top,base,edge):
    w,h=2*w,2*h
    im=Image.new('RGBA',(w,h))
    d=ImageDraw.Draw(im)
    rng=Random(204)
    for i,c in enumerate(('#110e0b','#201511',edge,'#332117')):
        d.rounded_rectangle((i,i,w-1-i,h-1-i),8-i,c)
    for y in range(4,h-4):
        for x in range(4,w-4):
            a=y/h
            v=rng.gauss(0,3)+sin(x*.15+y*.42)*1.4
            v+=15 if y<7 or x<6 else -20 if y>=h-9 or x>=w-7 else 0
            im.putpixel((x,y),tuple(max(0,min(255,round(t*(1-a)+b*a+v))) for t,b in zip(top,base))+(255,))
    d.line((9,4,w-10,4),'#ffdd94' if name=='active' else '#9c8057')
    if name=='active':
        for x,s in [(9,1),(w-10,-1)]:
            y=h//2
            d.polygon([(x,y-8),(x+6*s,y),(x,y+8)],'#ffce68')
    if name=='grip':
        for y in (16,23,30):
            d.line((6,y,22,y),'#41271b',2)
            d.line((6,y+2,22,y+2),'#f6d592',1)
    save(im,name)

panel('ledger',544,190,True)
panel('cabinet',306,402)
panel('seal',232,62)
button('stone',124,72,(107,100,87),(68,64,57),'#938167')
button('energy',253,30,(62,127,67),(36,75,35),'#aed078')
button('tab',92,40,(111,83,55),(61,41,29),'#b78a50')
button('active',92,40,(176,67,40),(99,27,22),'#ffc263')
button('hover',92,41,(127,94,56),(77,53,37),'#ffce7e')
button('grip',15,24,(212,167,90),(125,76,37),'#fff0b3')

def slate(name,hot):
    im=Image.new('RGBA',(184,82))
    d=ImageDraw.Draw(im)
    rng=Random(79)
    for j,c in enumerate(('#291e15','#57432d','#ac9264' if hot else '#877557','#403627')):
        a,b=j,183-j
        shape=[(a+10,a),(b-10,a),(b,a+10),(b,81-j-10),(b-10,81-j),(a+10,81-j),(a,81-j-10),(a,a+10)]
        d.polygon(shape,c)
    for y in range(4,78):
        for x in range(4,180):
            if min(x,183-x)+min(y,81-y)<18:continue
            k=round(rng.gauss(0,10)+sin(.24*x)*sin(y*.17)*3+10-y*.27)
            if x<8 or y<8: k+=21
            if x>=176 or y>=74:k-=24
            im.putpixel((x,y),(k+99+hot*35,k+94+hot*26,k+84+hot*10,255))
    d.line((106,71,163,14),'#aaa18a',4)
    d.line((104,69,161,12),'#1a1715',5)
    save(im,name)
slate('tile',False)
slate('lit',True)

# Wrapped fist, outlined on a 32 unit grid.
im=Image.new('RGBA',(64,64))
d=ImageDraw.Draw(im)
def poly(points,c):
    d.polygon([(x*2,y*2) for x,y in points],fill=c,outline='#201511',width=3)
poly([(7,29),(8,22),(3,15),(5,9),(10,8),(11,5),(16,5),(18,3),(23,5),(24,7),(28,9),(28,15),(24,21),(24,26),(14,30)],'#c57743')
for x,y in [(4,10),(9,7),(14,5),(20,5)]:
    d.rounded_rectangle((x*2,y*2,x*2+13,31),5,'#e49b63','#311b10',2)
    d.line((x*2+3,y*2+5,x*2+10,y*2+5),'#ffce8b',3)
poly([(6,20),(4,14),(10,11),(17,12),(18,15),(12,16),(14,20)],'#e8a36a')
poly([(6,21),(24,19),(26,27),(8,30)],'#ca4333')
d.line((15,47,47,43),'#ffe0a3',3)
d.line((19,54,47,49),'#f5bf75',3)
save(im,'fist')

im=Image.new('RGBA',(64,64)); d=ImageDraw.Draw(im)
poly([(9,29),(15,21),(14,10),(20,10),(19,21),(24,28),(17,27)],'#975228')
for x,y,r in [(17,28,13),(42,28,15),(30,15,14)]:
    d.ellipse((x-r,y-r,x+r,y+r),'#38954e','#132617',3)
d.ellipse((17,9,35,27),'#6fba3f')
d.line((21,21,25,15,31,13),'#b5e577',3)
save(im,'tree')
im=Image.new('RGBA',(64,64)); d=ImageDraw.Draw(im)
poly([(2,13),(30,13),(26,17),(23,28),(9,28),(6,17)],'#d9a345')
poly([(6,12),(8,9),(14,8),(15,6),(18,6),(19,8),(24,9),(26,12)],'#edbb5b')
d.line((22,35,25,49),'#ffdc83',4)
d.line((42,34,38,50),'#97541a',5)
save(im,'pot')

# Small cast bezels for the minimap. The coloured glass is clipped at runtime.
for name, trim, face in [('orb','#c18a49','#332219'),('orb-over','#ffe2a2','#704020'),('orb-on','#5df2c5','#104839')]:
    im=Image.new('RGBA',(168,84))
    d=ImageDraw.Draw(im)
    metals=['#100b09','#211409',trim,'#936339','#4c301c','#201510',face]
    for i,c in enumerate(metals):
        d.rounded_rectangle((i,10+i,124-i,73-i),32-i,c)
    for i,c in enumerate(metals+['#291e14','#100d09']):
        d.ellipse((84+i,i,167-i,83-i),c)
    d.arc((88,4,163,79),202,302,'#fff0b4',2)
    d.arc((88,4,163,79),18,132,'#623819',2)
    d.polygon([(7,42),(13,36),(19,42),(13,48)],trim)
    d.point((13,40),'#ffedc0')
    save(im,name)
im=Image.new('RGBA',(64,64))
for y in range(64):
    for x in range(64):
        r=((x-31.5)**2+(y-31.5)**2)**.5/32
        if r<1:
            v=int(96+108*(1-r*r)+47*exp(-((y-13)**2+(x-20)**2)/136))
            im.putpixel((x,y),(v,v,v,255))
save(im,'glass')

# A lacquered navigation ring with brass divisions and four jade bearings.
def bezel(size, colors):
    im=Image.new('RGBA',(size,size))
    d=ImageDraw.Draw(im)
    for i,c in enumerate(colors):
        d.ellipse((i,i,size-1-i,size-1-i),c)
    d.arc((4,4,size-5,size-5),198,302,'#ffe0a0',2)
    return im,d

metal=['#100a08','#211309','#936538','#dfb275','#ba8243','#603a18','#291910']
im,d=bezel(448,metal+['#412718','#52311c','#694125','#614028','#51311e','#432715','#342013','#29170c','#593819','#a26b34','#f3ca7a','#926235','#422813','#160e09'])
d.ellipse((24,24,423,423),(0,0,0,0))
for i in range(96):
    a=i*6.28318530718/96
    def polar(r,t=0):
        return (round(223.5+r*cos(a)-t*sin(a)),round(223.5+r*sin(a)+t*cos(a)))
    if i%12==0:
        d.polygon([polar(219),polar(212,9),polar(205),polar(212,-9)],'#e6af53','#26190d')
        d.polygon([polar(216),polar(212,5),polar(208),polar(212,-5)],'#43c9af' if i%24==0 else '#9d3521')
    else:
        d.line([polar(215),polar(208 if i%3==0 else 212)],'#ecc17a' if i%3==0 else '#b08246',2)
save(im,'map')
im,d=bezel(92,metal+['#75502a','#b58845','#21140b','#1e2523'])
for i in range(16):
    a=i*6.28318530718/16
    d.line([(46+r*cos(a),46+r*sin(a)) for r in (31,35)],'#a08551',2)
save(im,'dial')
im=Image.new('RGBA',(76,76))
d=ImageDraw.Draw(im)
d.polygon([(38,16),(49,41),(38,69),(27,41)],'#ffdf93','#120b07',2)
d.polygon([(38,18),(47,41),(38,38)],'#f94728')
d.polygon([(38,18),(38,38),(29,41)],'#9f2515')
d.polygon([(38,43),(47,41),(38,65)],'#ac9362')
d.ellipse((32,35,44,47),'#56e5ca','#462b19',2)
d.line([(32,14),(32,3),(44,14),(44,3)],'#ffdf87',3)
save(im,'needle')

im=Image.new('RGBA',(60,60))
d=ImageDraw.Draw(im)
for i,c in enumerate(['#130e0c','#ffdb85','#9b6637','#123646','#164b70','#24638a']):
    d.ellipse((i,i,59-i,59-i),c)
d.ellipse((7,5,47,46),'#2a8dba')
d.arc((15,4,44,55),0,360,'#53acbf',1)
for y in [17,30,43]:
    d.line((9,y,50,y),'#53acbf')
for pts in [[(6,21),(14,11),(25,8),(29,12),(26,16),(21,18),(17,26),(13,26),(16,32),(10,29)],
            [(19,31),(29,34),(32,39),(24,45),(22,50),(18,46),(19,41),(15,36)],
            [(32,13),(40,9),(48,16),(51,23),(45,24),(42,32),(39,28),(33,30),(28,21),(35,19)],
            [(41,37),(48,35),(49,41),(42,46),(38,42)]]:
    d.polygon(pts,'#95c958','#264e39',2)
d.arc((5,5,54,54),200,275,'#fff7c4',3)
d.line((14,16,18,13),'#efffb4',2)
save(im,'globe')
