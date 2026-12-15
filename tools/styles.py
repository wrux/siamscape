"""Build the Siamscape combat glyphs from 40-pixel sprite coordinates."""
from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[1] / 'assets/ui'
ink, skin, shade, shine = '#20161a', '#df8954', '#994238', '#ffd293'
ivory, blue, deep, cyan = '#fff0c4', '#3896aa', '#1c4772', '#86efd4'
amber, gold, red = '#c16a24', '#ffcf58', '#c93926'


def poly(points, color, edge=ink):
    draw.polygon(points, fill=color, outline=edge)


def line(points, color, width=1):
    draw.line(points, fill=color, width=width)


def fist(x, y, wrapped=False):
    def shape(points, color, edge=ink):
        poly([(x+a,y+b) for a,b in points], color, edge)
    shape([(1,8),(5,3),(13,2),(19,5),(20,12),(16,18),(5,17),(1,13)], skin)
    shape([(3,14),(13,13),(19,9),(18,14),(15,17),(5,16)], shade, None)
    for k in range(4):
        a, b = x+2+k*4, y+[4,2,1,3][k]
        draw.rounded_rectangle((a,b,a+5,b+8),2,skin,ink)
        line([(a+1,b+3),(a+2,b+1),(a+4,b+1)],shine)
        line([(a+1,b+7),(a+4,b+6)],shade)
    shape([(1,11),(4,8),(11,8),(13,11),(10,13),(7,12),(5,15)],skin)
    line([(x+3,y+11),(x+5,y+9),(x+10,y+9)],shine)
    if wrapped:
        shape([(4,15),(10,14),(18,11),(19,17),(6,21)],ivory)
        line([(x+6,y+18),(x+17,y+14)],amber)
        shape([(6,20),(18,16),(19,19),(7,23)],blue)
        line([(x+7,y+20),(x+17,y+17)],cyan)


def arm(wrapped):
    poly([(3,35),(11,22),(11,15),(26,15),(25,22),(20,37),(7,38)],skin)
    poly([(6,37),(15,29),(19,20),(25,18),(19,36)],shade,None)
    line([(6,33),(12,24),(13,19)],shine,2)
    if wrapped:
        poly([(6,30),(11,18),(25,19),(20,34)],ivory)
        for i in range(3):
            line([(10-i,21+i*4),(23-i,25+i*3)],amber)
        line([(10,27),(22,24)],blue,2)
    fist(7,3,wrapped)


def shield():
    poly([(20,2),(27,8),(36,10),(33,24),(28,32),(20,38),(12,32),(7,24),(4,10),(13,8)],amber)
    poly([(20,4),(26,9),(34,11),(31,24),(26,31),(20,35),(14,31),(9,24),(6,11),(14,9)],gold,None)
    poly([(20,7),(25,11),(31,13),(28,24),(20,32),(12,24),(9,13),(15,11)],deep)
    poly([(20,9),(20,30),(14,23),(11,14)],blue,None)
    poly([(20,11),(25,19),(20,27),(15,19)],gold)
    line([(19,15),(17,19),(19,21)],ivory)


def flare(x,y):
    poly([(x,y-6),(x+1,y-1),(x+5,y),(x+1,y+1),(x,y+6),(x-1,y+1),(x-5,y),(x-1,y-1)],gold,None)
    line([(x,y-2),(x,y+2)],ivory)


for name in ['punch','jab','kick','hook','block','guard','balanced','auto']:
    image = Image.new('RGBA',(40,40))
    draw = ImageDraw.Draw(image)
    if name in ('punch','jab'):
        arm(name=='jab')
        flare(33,9)
        line([(27,23),(24,31)],gold,2)
        line([(31,20),(29,26)],ivory)
    elif name=='kick':
        poly([(2,24),(13,17),(25,13),(33,4),(37,5),(38,10),(34,16),(33,21),(30,24),(24,23),(9,35),(3,33)],skin)
        poly([(6,32),(23,20),(31,20),(36,11),(32,22),(24,22),(9,34)],shade,None)
        line([(6,24),(16,18),(26,14),(33,6)],shine,2)
        poly([(15,16),(22,13),(27,24),(20,28)],red)
        line([(18,16),(22,26)],gold,2)
        line([(24,14),(27,18)],shade)
        for i in range(3):
            line([(4+i*5,16-i*3),(10+i*5,10-i*3)],gold)
        flare(34,30)
    elif name=='hook':
        poly([(4,9),(19,3),(32,7),(38,14),(36,26),(30,32),(20,34),(19,29),(29,24),(31,16),(25,9),(17,7)],gold)
        line([(29,8),(35,14),(34,21)],ivory,2)
        poly([(8,23),(24,22),(27,32),(14,37),(7,33)],skin)
        fist(3,11,True)
    elif name=='block':
        shield()
        flare(32,10)
    elif name=='guard':
        shield()
        fist(1,14,True)
        fist(18,12,True)
    elif name=='balanced':
        for x,y,c in [(10,27,red),(30,27,blue),(20,11,gold)]:
            draw.ellipse((x-9,y-9,x+9,y+9),c,ink,2)
            draw.arc((x-6,y-6,x+6,y+6),190,305,ivory,2)
        poly([(20,11),(24,20),(32,27),(8,27),(16,20)],amber)
        flare(20,22)
    else:
        shield()
        poly([(2,18),(11,5),(12,11),(28,11),(37,16),(38,24),(33,29),(26,31),(31,24),(30,20),(25,18),(12,18),(12,24)],red)
        line([(5,17),(10,10),(10,13),(28,13),(34,16)],ivory,2)
        line([(35,18),(36,23),(33,27)],gold)
    image.save(OUT / f'style-{name}.png')
