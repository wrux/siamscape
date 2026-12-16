"""Bagan seal medallions and a reusable bamboo writing stylus."""
from math import cos, sin, pi
from PIL import Image, ImageDraw
from geometry import OUT, lathe, gold, dark, save

COLOURS = dict(wind='63ddd1', tide='489aec', rain='7482fe', dawn='ff8b38',
               mountain='76c456', lunar='cb98fa', eclipse='ef4f72')


def sprite(kind, colour):
    image = Image.new('RGBA',(192,192))
    pen = ImageDraw.Draw(image)
    ink, ivory, brass = '#271729', '#fff7c0', '#edb753'
    if kind == 'stylus':
        for width, tint in [(33,ink),(23,brass),(11,'#cc6426')]:
            pen.line((40,150,151,39),tint,width)
        pen.polygon([(17,177),(32,139),(53,161)],ink)
        pen.polygon([(26,168),(34,145),(47,157)],ivory)
        for t in (40,52,124,145):
            pen.line((t-11,179-t,t+12,202-t),ink,11)
            pen.line((t-9,181-t,t+10,200-t),'#60ead4',6)
        pen.ellipse((135,20,173,58),brass,ink,6)
    else:
        def circle(x,y,r,fill):
            pen.ellipse((x-r,y-r,x+r,y+r),fill)
        for y,r,tint in [(102,86,ink),(102,79,'#924520'),(91,80,ink),(91,74,brass),
                         (91,65,'#853b24'),(91,59,'#'+colour),(91,49,ink)]:
            circle(96,y,r,tint)
        for i in range(12):
            a=i*pi/6
            circle(96+65*sin(a),91+65*cos(a),5,ivory)
        if kind == 'wind':
            for x,y in [(98,73),(118,97),(88,119)]:
                pen.line((61,y,x,y),ivory,9)
                pen.arc((x-13,y-26,x+13,y),180,450,ivory,8)
        elif kind == 'tide':
            for y in [76,98,120]:
                pen.line([(60+i,y+7*sin(i*pi/36)) for i in range(73)],ivory,9)
        elif kind == 'rain':
            pen.polygon([(96,53),(75,90),(117,90)],ivory)
            circle(96,101,24,ivory)
            circle(104,104,10,'#'+colour)
        elif kind == 'dawn':
            pen.pieslice((70,74,122,126),180,360,ivory)
            pen.line((58,114,134,114),ivory,8)
            for i in range(-2,3):
                a=i*pi/5
                pen.line([(96+r*sin(a),100-r*cos(a)) for r in (32,42)],ivory,7)
        elif kind == 'mountain':
            pen.polygon([(55,115),(81,74),(91,87),(107,60),(137,115)],ivory)
            pen.polygon([(82,115),(105,84),(124,115)],'#'+colour)
        elif kind == 'lunar':
            circle(94,90,35,ivory)
            circle(108,79,31,ink)
            pen.polygon([(114,60),(120,77),(134,84),(120,90),(114,106),(108,90),(94,84),(108,77)],ivory)
        else:
            circle(96,91,36,ivory)
            circle(90,86,29,ink)
            pen.line((54,104,137,77),'#'+colour,8)
    image.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/'ui'/f'seal-{kind}.png')


def build():
    for key,tint in COLOURS.items():
        sprite(key,tint)
    sprite('stylus',None)
    lathe('e59f43',0,-.17,0,[(0,.012),(.06,.029),(.43,.029)],10)
    for h in [-.11,-.08,.16,.22]:
        lathe(dark,0,h,0,[(0,.032),(.02,.032)],10)
    lathe(gold,0,.26,0,[(0,.025),(.04,.04),(.07,.012)],10)
    save('work-stylus')


if __name__ == '__main__':
    build()
