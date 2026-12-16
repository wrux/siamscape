"""The Chatuchak festival sash and its seven enamel feather tokens."""
from math import pi
from PIL import Image, ImageDraw
from geometry import OUT, box, gold, save
from characters import form, band

FEATHERS = dict(spice='f55e22', silk='ed73af', jade='30d2a4', gold='fed948',
                palace='af74f6', mask='59b6f8', moon='d4f1ff')
INK = '211b37'


def icon(key,tint,index):
    im=Image.new('RGBA',(192,192))
    p=ImageDraw.Draw(im)
    p.ellipse((10,18,180,185),'#7a361e','#'+INK,9)
    p.ellipse((10,7,180,176),'#ffd864','#'+INK,9)
    p.ellipse((28,25,162,159),'#'+INK,'#ba6521',7)
    p.polygon([(49,115),(65,76),(104,48),(148,40),(139,81),(117,88),
               (133,90),(102,119),(74,124),(79,111),(66,119)],'#'+tint)
    p.line([(36,151),(78,98),(128,60)],'#fff4ca',9)
    for i in range(index):
        x=72+i*10
        p.line((x,145,x+5,131),'#fff4ca',5)
    im.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/'ui'/f'token-{key}.png')


def sash():
    form(INK,[(1.01,.276,.217,0),(1.095,.286,.213,0),(1.19,.263,.193,0)],20)
    for i in [0,1]:
        band(gold,1.016+i*.157,.283-i*.011,.222-i*.014,.016)
    im=Image.new('RGBA',(192,192))
    pen=ImageDraw.Draw(im)
    pen.rounded_rectangle((8,31,184,100),19,'#'+INK,'#f1ae3c',10)
    for i,tint in enumerate(FEATHERS.values()):
        x=(i-3)*.061
        z=.233-1.6*x*x
        length=.28-abs(x)*.63
        box(INK,x,1.0-length/2,z,.06,length,.03,x*.42)
        box(gold,x,1.078,z,.076,.076,.038,pi/4)
        box(tint,x,1.078,z+.021,.055,.055,.013,pi/4)
        box(tint,x,.99-length/2,z+.02,.034,length,.014,x*.42)
        box(gold,x*1.05,.99-length,z+.024,.037,.037,.02,pi/4)
        u=24+i*24
        pen.polygon([(u,45),(u+13,68),(u+8,137),(u,170-abs(i-3)*14),(u-8,137),(u-13,68)],
                    '#'+tint,'#'+INK,4)
        pen.line((u,85,u,128),'#fff4ca',4)
    for side in (-1,1):
        for i in range(3):
            box('447f94',side*(.06+i*.058),1.095,-.227+i*.012,.03,.13,.02,side*.37)
    im.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/'ui'/'magpie-sash.png')
    save('magpie-sash')


if __name__=='__main__':
    for i,(name,colour) in enumerate(FEATHERS.items(),1):
        icon(name,colour,i)
    sash()
