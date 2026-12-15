"""Draw the original HUD textures and inventory symbols. Requires Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw
import random, math

out=Path(__file__).resolve().parents[1]/'assets/ui'
out.mkdir(exist_ok=True)
rng=random.Random(42)
ink='#271c18'
gold='#d59847'
light='#ffe2a2'

def frame(name,w,h,paper=False):
    image=Image.new('RGBA',(w,h))
    d=ImageDraw.Draw(image)
    for i,c in enumerate([ink,'#b07b40','#684528','#443326','#805735','#241811',gold,'#493221']):
        d.rounded_rectangle((i,i,w-1-i,h-1-i),radius=max(0,9-i),fill=c)
    for y in range(8,h-8):
        for x in range(8,w-8):
            edge=min(x,y,w-x,h-y)
            n=rng.gauss(0,3)+math.sin(y*.6+x*.03)*1.5-max(0,22-edge)*1.65
            base=(227,204,160) if paper else (59,45,36)
            image.putpixel((x,y),tuple(int(k+n) for k in base)+(255,))
    for x,s in [(6,1),(w-7,-1)]:
        for y,t in [(6,1),(h-7,-1)]:
            d.polygon([(x+s*a,y+t*b) for a,b in [(-4,-2),(2,-4),(25,-3),(15,2),(8,2),(2,8),(2,15),(-3,25)]],fill=gold,outline=ink)
            d.ellipse((x-2,y-2,x+2,y+2),fill=light,outline=ink)
    image.save(out/(name+'.png'))

frame('teak',282,340)
frame('journal',520,144,True)
frame('crest',232,62)
frame('map',224,224)

def icon(name):
    global im,d
    im=Image.new('RGBA',(64,64))
    d=ImageDraw.Draw(im)
def save(name):
    im.save(out/(name+'.png'))
def oval(rect,c):
    d.ellipse(rect,fill=c,outline=ink,width=3)
def block(rect,c):
    d.rounded_rectangle(rect,4,fill=c,outline=ink,width=3)
def poly(points,c):
    d.polygon(points,fill=c,outline=ink,width=2)

icon('skills')
for i,c in enumerate(['#bd483b','#518f66','#5f92b6']):
    x=8+i*16
    y=[29,8,18][i]
    block((x,y,x+14,55),c)
    d.line((x+4,y+4,x+4,49),fill=light,width=2)
save('skills')
icon('pack')
oval((20,4,44,26),'#915125')
block((10,14,54,57),'#8d4727')
block((14,33,50,54),'#b06939')
poly([(9,15),(55,15),(50,31),(32,40),(13,30)],'#d08b44')
block((27,29,37,44),gold)
save('pack')
icon('quests')
block((10,11,53,55),'#995231')
block((15,6,55,49),'#eed5a2')
for y in (18,25,32,39):
    d.line((21,y,46,y),fill='#854e36',width=2)
poly([(37,6),(47,6),(47,29),(42,24),(37,29)],'#ad3226')
save('quests')
icon('holy_basil')
for x,y,c in [(4,15,'#599343'),(28,3,'#8db74a'),(32,27,'#51974d')]:
    poly([(x,y),(x+20,y+5),(x+26,y+17),(x+22,y+27),(x+7,y+22)],c)
    d.line((x+5,y+5,x+22,y+23),fill='#d0dc73',width=2)
d.line((19,60,49,27),fill='#a6bb52',width=4)
save('holy_basil')
icon('baht')
for x,y in [(7,44),(24,42),(8,33),(22,28),(21,16),(34,46)]:
    oval((x,y,x+25,y+13),gold)
    d.line((x+6,y+4,x+17,y+4),fill=light,width=2)
save('baht')
icon('pad_kra_pao')
oval((3,15,61,54),'#deceb4')
oval((10,18,40,44),'#fff3d6')
for i in range(23):
    x,y=rng.randint(29,45),rng.randint(20,35)
    d.ellipse((x,y,x+8,y+7),fill=rng.choice(['#a85424','#854119','#568233','#ce3623']))
save('pad_kra_pao')
icon('boxing_wraps')
for x,y in [(4,11),(22,27)]:
    block((x,y,x+36,y+24),'#deb882')
    for i in range(6,35,6):
        d.line((x+i,y+3,x+i-3,y+21),fill='#fff4c4',width=3)
    oval((x+23,y,x+37,y+24),'#a9754b')
save('boxing_wraps')

icon('river_prawn')
for i in range(5):
    d.line((34+i*4,31,25+i*4,51),fill='#994524',width=3)
for x,y,r in [(20,48,6),(30,46,8),(39,41,9),(46,32,10),(45,22,11),(33,17,12)]:
    oval((x-r,y-r,x+r,y+r),'#e57138')
    d.line((x-r+4,y-3,x+1,y-6),fill='#ffd479',width=3)
poly([(25,9),(5,10),(19,17),(11,24),(32,29)],'#ed8047')
poly([(18,45),(7,38),(5,52),(17,58),(23,53)],'#d05431')
oval((23,14,29,20),ink)
save('river_prawn')

icon('bamboo')
for x in [5,17,29]:
    poly([(x,49),(x+20,5),(x+32,11),(x+12,55)],'#94a543')
    d.line((x+5,45,x+21,12),fill='#dbea81',width=2)
    oval((x+19,5,x+32,12),'#e8d887')
poly([(10,29),(49,43),(53,34),(14,21)],'#ae6238')
save('bamboo')
icon('basket')
oval((11,3,53,50),'#d49e50')
oval((17,8,47,49),'#483121')
poly([(3,22),(61,22),(52,55),(12,55)],'#be793e')
for x in range(8,58,7):
    d.line((x,24,14+(x-8)*.72,54),fill='#75412b',width=3)
for y in range(28,54,7):
    margin=5+(y-24)//4
    d.line((margin,y,64-margin,y),fill='#e8b569',width=3)
oval((3,15,61,30),'#dea14d')
oval((9,18,55,26),'#583524')
save('basket')
