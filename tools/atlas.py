"""Illustrated travel chart in world coordinates. Project symbols to the HUD aspect ratio."""
from math import cos, sin, pi
from random import Random
from PIL import Image, ImageDraw, ImageFont

def draw_atlas(towns,roads):
    rng=Random(322)
    paper=Image.new('RGB',(1200,1176),'#ddc48d')
    draw=ImageDraw.Draw(paper)
    ink='#5b3523'
    def xy(x,z): return round((x+576)*1200/896),round((z+832)*1176/1408)
    def oval(x,y,r,c,w=None):
        draw.ellipse((x-r,y-r,x+r,y+r),fill=c,outline=w,width=2)
    # Dry brush fields and little contours, with an aged border.
    for i in range(6800):
        x,y=rng.randrange(1200),rng.randrange(1176)
        w=rng.randrange(2,17)
        draw.ellipse((x,y,x+w,y+w*.27),fill=rng.choice(['#d9be87','#e6cc97','#dac089']))
    for i in range(34):
        c=(158+i*2,124+i*2,71+i*2)
        draw.rectangle((i,i,1199-i,1175-i),outline=c)
    for i,c in [(7,ink),(10,ink),(16,'#f2cf77')]:
        draw.rectangle((i,i,1199-i,1175-i),outline=c,width=2)
    def peak(x,y,w):
        draw.polygon([(x-w,y),(x-w*.47,y-w*.65),(x-w*.36,y-w*.51),(x,y-w*1.35),(x+w*.8,y)],fill='#c39c5c',outline='#87663a',width=2)
        draw.polygon([(x,y-w*1.35),(x+w*.8,y),(x+w*.4,y-w*.18),(x+w*.2,y),(x-w*.05,y-w*.47)],fill='#886a41')
        draw.line([(x-w*.4,y-w*.44),(x-w*.1,y-w*1.16),(x-w*.14,y-w*.63)],fill='#f9e2a3',width=3)
        draw.arc((x-w,y-4,x+w,y+9),4,176,fill='#ad834c',width=2)
    for x,y in [(148,78),(298,290),(946,156),(165,655),(419,853),(980,990),(1045,504),(412,1050)]:
        for k in range(8):
            peak(x+rng.randint(-82,82),y+k*9,rng.randint(22,51))
    for i in range(130):
        x,y=rng.randrange(60,1135),rng.randrange(55,1125)
        if x>930 and y>920: continue
        for k in range(rng.randrange(3,12)):
            u,v=x+rng.randrange(-40,40),y+rng.randrange(-20,20)
            draw.line((u,v,u,v+12),fill='#785a36',width=3)
            oval(u,v,7,'#839053','#586037')
            oval(u-2,v-2,3,'#b4b465')
    from geography import atlas
    atlas(draw,xy,peak)
    from ayutthaya import chart
    chart(draw,xy,wide=True)
    import lamphun
    lamphun.chart(draw,xy,wide=True)
    import chiang_rai
    chiang_rai.chart(draw,xy)
    import sipsongbana
    sipsongbana.chart(draw,xy)
    import hatyai
    hatyai.chart(draw,xy)
    import thonburi
    thonburi.chart(draw,xy)
    import phraya
    phraya.chart(draw,xy)
    for route in roads:
        pts=[xy(x*128,z*128) for x,z in route]
        for c,w in [('#f4d9a0',16),('#83522e',9),('#fff0b8',5)]:
            draw.line(pts,fill=c,width=w,joint='curve')
        for a,b in zip(pts,pts[1:]):
            for j in range(1,6):
                oval(a[0]+(b[0]-a[0])*j/6,a[1]+(b[1]-a[1])*j/6,3,'#9f6230')
    def tower(x,y,h,c):
        draw.polygon([(x-14,y),(x-14,y-9),(x-10,y-11),(x-8,y-h*.54),(x-3,y-h*.71),(x,y-h),(x+4,y-h*.71),(x+11,y-h*.42),(x+11,y-10),(x+15,y-7),(x+15,y)],fill=c,outline=ink,width=2)
        draw.polygon([(x,y-3),(x+1,y-h*.77),(x+8,y-h*.4),(x+9,y-3)],fill='#a2562b')
        for i in [5,11,18]:
            draw.line((x-10,y-i,x+10,y-i),fill=ink,width=2)
    def hall(x,y,c):
        draw.rectangle((x-20,y-18,x+20,y),fill='#efc064',outline=ink,width=2)
        for k in range(-2,3):
            draw.line((x+8*k,y-15,x+8*k,y),fill=ink,width=3)
        for j in [0,9]:
            draw.polygon([(x-28,y-22-j),(x-17,y-20-j),(x,y-41-j),(x+17,y-20-j),(x+28,y-22-j),(x+21,y-13-j),(x-21,y-13-j)],fill=c,outline=ink,width=2)
    # Teak house and the ochre outcrops flank the Phrae crossroads.
    x,y=xy(-145,-522)
    draw.rectangle((x-11,y-10,x+11,y),fill='#ec9780',outline=ink,width=2)
    draw.polygon([(x-14,y-10),(x-9,y-15),(x-5,y-15),(x,y-20),(x+5,y-15),
                  (x+9,y-15),(x+14,y-10)],fill='#9a4937',outline=ink)
    for dx in (-7,0,7):
        draw.line((x+dx,y-7,x+dx,y-2),fill=ink,width=3)
    x,y=xy(-98,-526)
    for dx,h in [(-8,9),(0,17),(8,12)]:
        u=x+dx
        draw.polygon([(u-4,y),(u-1,y-h),(u+1,y-h),(u+4,y)],fill='#b66a39',outline=ink)
        draw.ellipse((u-4,y-h-2,u+4,y-h+2),fill='#dd8e4e',outline=ink)
    px,py=xy(0,-536)
    for side in (-1,1):
        peak(px+side*10,py,9)
    draw.arc((px-10,py-10,px+10,py+5),180,360,fill='#386049',width=4)
    px,py=xy(-391,-657)
    peak(px,py,24)
    tower(px,py-22,29,'#f3c35e')
    for key,(_,x,z,_,_) in towns.items():
        u,v=xy(x*128,z*128)
        draw.ellipse((u-51,v-18,u+51,v+15),fill='#e9ce8a',outline=ink,width=3)
        if key in ('luang-prabang','chiang-rai','sipsongbana','chiang-mai','bangkok'):
            draw.arc((u-50,v-18,u+50,v+13),0,180,fill='#337e87',width=8)
        if key=='luang-prabang':
            draw.polygon([(u-37,v),(u,v-33),(u+37,v)],fill='#7b903e',outline=ink)
            tower(u,v-15,44,'#ffc237')
        elif key=='chiang-rai':
            draw.polygon([(u-48,v),(u-26,v-28),(u-4,v)],fill='#789043',outline=ink)
            tower(u-26,v-15,34,'#ffd258')
            hall(u+16,v,'#a43d29')
        elif key=='sukhothai':
            draw.ellipse((u-44,v-10,u+44,v+10),fill='#4c9493',outline=ink)
            for s in [-1,1]:
                tower(u+24*s,v,27,'#c27440')
            tower(u,v,56,'#bf6c37')
            draw.ellipse((u-7,v-56,u+7,v-39),fill='#efb852',outline=ink,width=2)
            draw.line((u,v-66,u,v-52),fill=ink,width=2)
        elif key in ('bagan','ayutthaya','lamphun'):
            for j in [-1,1,0]:
                tower(u+j*24,v,60-24*abs(j),'#c06832' if key in ('bagan','ayutthaya') else '#ffc641')
        elif key=='chiang-mai':
            hall(u,v,'#bd4930')
            for s in [-1,1]:
                draw.rectangle((u+s*25-15,v-17,u+s*25+15,v),fill='#ae5334',outline=ink,width=2)
                for j in range(-1,2):
                    draw.rectangle((u+s*25+11*j-4,v-23,u+s*25+11*j+4,v-16),fill='#c2683b',outline=ink)
        else:
            tower(u-21,v-4,41,'#ffcd55')
            hall(u+7,v,'#347266' if key in ('hatyai','sipsongbana') else '#b5402a')
    x,y=xy(10,128)
    draw.line([(x,y),(x+8,y+9),(x+3,y+18),(x+10,y+22)],fill=ink,width=3)
    star=[(x+sin(i*pi/5)*r,y-6-cos(i*pi/5)*r) for i in range(10) for r in [18 if i%2==0 else 8]]
    draw.polygon(star,fill='#d85138',outline=ink,width=2)
    oval(x,y-6,5,'#ffda69',ink)
    # Mill Bend beside the elbow of the road to Hatyai.
    x,y=xy(14,256)
    draw.ellipse((x-18,y-5,x+21,y+9),fill='#4a9896',outline=ink,width=2)
    for r in (15,10):
        draw.ellipse((x-r,y-r-6,x+r,y+r-6),outline=ink,width=3)
    for i in range(8):
        a=i*pi/4
        draw.line([(x,y-6),(x+15*cos(a),y-6+15*sin(a))],fill=ink,width=2)
    oval(x,y-6,4,'#ffcb65',ink)
    # Position the sails above the pans, clear of the live Hatyai label.
    x,y=xy(-149,376)
    draw.polygon([(x-22,y-7),(x+19,y-7),(x+10,y+2),(x-30,y+2)],fill='#67baba',outline=ink,width=2)
    draw.polygon([(x-10,y-4),(x,y-32),(x+10,y-4)],fill='#b47b47',outline=ink,width=3)
    for i in range(6):
        a=i*pi/3
        def sail(d,r): return x+r*cos(a+d),y-29+r*sin(a+d)
        draw.polygon([sail(0,2),sail(-.21,23),sail(.21,23)],fill='#fff2c3',outline=ink,width=2)
        draw.line([sail(-.16,20),sail(.16,20)],fill='#ba482b',width=3)
    oval(x,y-29,5,'#ffcb65',ink)
    # Compass rose in the south-east margin.
    x,y=1032,1018
    for r in (80,75,53):
        draw.ellipse((x-r,y-r,x+r,y+r),outline='#896033',width=2)
    for i in range(8):
        a=i*pi/4
        def polar(d,r): return x+cos(a+d)*r,y+sin(a+d)*r
        tip=polar(0,91 if i%2==0 else 51)
        for s in (-1,1):
            draw.polygon([(x,y),polar(s*.7,20),tip],fill='#944425' if s<0 else '#ffe49b',outline=ink,width=2)
    oval(x,y,9,'#eeba43',ink)
    draw.line([(x-9,y-98),(x-9,y-121),(x+9,y-98),(x+9,y-121)],fill=ink,width=4)
    return paper
