"""Kite Meadow and Hatyai festival back pieces. Project the same shapes onto pack icons."""
from math import sin, cos, pi, atan2, hypot
from PIL import Image, ImageDraw
from geometry import OUT, verts, box, face, save, gold, dark, wood
from accessories import harness

cream, jade, blue, red, coral, violet = 'fff3ba','19c8ad','15558b','b82332','ff6636','873ac0'


def panel(colour, points, depth=0):
    corners = [(x,y+1.36,-.39-depth) for x,y in points]
    face(colour,*corners)
    face(colour,*reversed(corners))


def rod(a,b,colour=gold,width=.025,depth=.025):
    x,y = a
    u,v = b
    box(colour,(x+u)/2,1.36+(y+v)/2,-.39-depth,hypot(u-x,v-y),width,.02,atan2(v-y,u-x))


def jewel(x,y,w,h,colour,depth=.05):
    for i,c in enumerate([gold,colour,cream]):
        k = [1,.75,.32][i]
        panel(c,[(x,y+h*k),(x+w*k,y),(x,y-h*k),(x-w*k,y)],depth+i*.005)


def tassel(x,y,c):
    rod((x,y),(x,y-.13),gold,.017)
    panel(c,[(x,y-.09),(x+.052,y-.235),(x-.052,y-.235)],.02)
    rod((x-.027,y-.137),(x+.027,y-.137),cream,.018)


def fan(frame=False):
    pivot=(0,-.39)
    def edge(i,r):
        angle=i*pi/16
        return (sin(angle)*r,cos(angle)*r+pivot[1])
    for i in range(-6,6):
        if not frame:
            for j,(inner,outer,palette) in enumerate([
                (.16,.54,[red,coral]),(.54,.59,[cream,gold]),
                (.59,.84,[blue,'11776f']),(.84,.9,[gold,cream])]):
                panel(palette[i%2],[edge(i,inner),edge(i,outer),edge(i+1,outer),edge(i+1,inner)],j*.003)
            jewel(*edge(i+.5,.714),.049,.09,jade)
        else:
            rod(edge(i,.68),edge(i+1,.68),red,.045)
            rod(edge(i,.84),edge(i+1,.84),gold,.035)
    for i in range(-6,7):
        rod(pivot,edge(i,.93),wood if frame else gold,.032 if frame else .015)
    jewel(*pivot,.125,.15,red)
    if not frame:
        tassel(0,-.45,red)


def canopy():
    for i in range(10):
        x,u=(i-5)*.136,(i-4)*.136
        def brim(t):
            return .09-.42*t*t
        panel([red,coral][i%2],[(0,.55),(x,brim(x)),((x+u)/2,brim((x+u)/2)-.08),(u,brim(u))])
        rod((0,.55),(x,brim(x)),gold,.016)
        rod((x,brim(x)),(u,brim(u)),cream,.028)
        if i%2==0:
            tassel(x,brim(x),jade)
    tassel(.68,brim(.68),jade)
    rod((0,-.46),(0,.57),wood,.06,-.035)
    jewel(0,.54,.07,.11,jade)


def kite(spirit):
    for side in (-1,1):
        outline = [(0,.64),(.25,.33),(.89,.46),(.68,.07),(.41,-.09),(.29,-.36),(0,-.18)] if spirit else [(0,.56),(.52,.12),(.23,-.04),(.38,-.41),(0,-.23)]
        colours = [violet,blue,jade,blue,violet] if spirit else [red,coral,red]
        for i,(a,b) in enumerate(zip(outline,outline[1:])):
            a,b=(side*a[0],a[1]),(side*b[0],b[1])
            panel(colours[i%len(colours)],[(0,.1),a,b])
            rod(a,b,gold,.031)
            rod((0,.1),a,cream,.014)
        if spirit:
            jewel(side*.51,.216,.139,.108,violet)
        tassel(side*outline[-2][0],outline[-2][1],jade if spirit else coral)
    jewel(0,.1,.18,.32,jade if spirit else blue)


def icon(name):
    # Draw back-to-front, with a dark rim for legibility on the inventory wood.
    image=Image.new('RGBA',(192,192))
    draw=ImageDraw.Draw(image)
    xs,ys=zip(*(v[:2] for v in verts))
    scale=169/max(max(xs)-min(xs),max(ys)-min(ys))
    def xy(v):
        return (96+(v[0]-(max(xs)+min(xs))/2)*scale,96-(v[1]-(max(ys)+min(ys))/2)*scale)
    triangles=[verts[i:i+3] for i in range(0,len(verts),3) if verts[i][5]<-.01]
    for tri in triangles:
        draw.line([xy(v) for v in tri+[tri[0]]],fill='#26151d',width=14,joint='curve')
    for tri in sorted(triangles,key=lambda t:-sum(v[2] for v in t)):
        colour=tuple(round(255*c**(1/2.2)) for c in tri[0][6:9])
        draw.polygon([xy(v) for v in tri],fill=colour)
    image.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/'ui'/f'{name}.png')


def build():
    for name in ['bamboo-pins','rain-ribs']:
        for i in range(4):
            x=i*.17
            rod((x,0),(x+.44,.77),'8caa42' if name=='bamboo-pins' else wood,.116)
            rod((x+.38,.66),(x+.44,.77),cream,.115)
        rod((.19,.52),(.75,.23),red,.15,.06)
        rod((.19,.52),(.75,.23),gold,.042,.08)
        icon(name)
        verts.clear()
    fan(True)
    icon('teak-frame')
    verts.clear()
    for name,shape in [('festival-kite',lambda:kite(False)),('padauk-canopy',canopy),
                       ('ceremonial-fan',fan),('spirit-glider',lambda:kite(True))]:
        shape()
        icon(name)
        harness()
        box(dark,0,1.36,-.303,.19,.16,.152)
        save(name)


if __name__=='__main__':
    build()
