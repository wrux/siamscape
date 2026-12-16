"""Gilded lacquer tiger spirits, temple plinths and a woven ward sash."""
from math import pi, sin, cos
from PIL import Image, ImageDraw
from characters import oval, form, band
from geometry import OUT, box, lathe, save, gold

INK, CREAM, JADE, RED = '291a26', 'fff1c1', '138376', 'b42e25'
FIRE, SUN = 'e56a1e', 'ffcd4e'


def plinth():
    lathe('663c37',0,0,0,[(0,1.07),(.16,1.04),(.27,.84),(.48,.75),(.55,.98)],12)
    for y,r,c in [(.1,1.08,gold),(.24,.94,JADE),(.31,.87,gold),(.53,1.,gold)]:
        lathe(c,0,y,0,[(0,r),(.07,r*.97)],12)
    lathe('6b1926',0,.6,0,[(0,.92),(.03,.89)],12)
    for i in range(8):
        a=i*pi/4
        lathe(SUN,.69*cos(a),.63,.69*sin(a),[(0,.113),(.03,.07)],4)
    lathe(gold,0,.63,0,[(0,.4),(.04,.34)],8)
    lathe(JADE,0,.67,0,[(0,.23),(.06,.12)],8)
    save('tiger-plinth')


def mask():
    form(FIRE,[(-.55,.28,.27,.08),(-.35,.62,.42,.03),(.02,.84,.52,0),
               (.39,.72,.45,0),(.58,.39,.31,-.03),(.62,.12,.18,-.03)],14)
    oval(INK,0,-.36,.39,.39,.208,.123)
    oval(RED,0,-.445,.49,.22,.08,.045)
    for s in (-1,1):
        # Rounded ears, tiered gold side flares and tassels.
        oval(INK,s*.628,.424,-.06,.221,.229,.14)
        oval(SUN,s*.628,.424,.05,.15,.157,.075)
        oval(RED,s*.628,.424,.11,.091,.11,.04)
        for j in range(3):
            oval([gold,RED,gold][j],s*(.71-j*.05),.09-j*.16,.09,
                 .29,.105,.105,8,s*(.53-j*.22))
        lathe(gold,s*.617,-.57,.05,[(0,.07),(.27,.028)],8)
        lathe(RED,s*.617,-.82,.05,[(0,.08),(.19,.042),(.27,.048)],7)
        for i in range(3):
            oval(INK,s*(.49+.092*i),-.23+i*.15,.30,.195,.046,.066,8,s*.46)
        oval(CREAM,s*.205,-.209,.497,.275,.176,.136)
        lathe(CREAM,s*.265,-.528,.56,[(0,.014),(.194,.067)],7)
        oval(INK,s*.307,.102,.437,.252,.16,.094,10,s*.24)
        oval(SUN,s*.307,.099,.512,.174,.089,.044,10,s*.24)
        oval(INK,s*.305,.103,.553,.028,.079,.018,7)
        oval(CREAM,s*.272,.137,.57,.025,.023,.012,6)
        oval(CREAM,s*.355,.274,.393,.333,.069,.096,10,s*.31)
        for i in range(2):
            oval(INK,s*(.145+.09*i),.5-i*.111,.343+i*.075,.151,.037,.048,8,s*.36)
    oval(INK,0,-.104,.636,.142,.093,.081,8)
    for i,c in enumerate((gold,JADE,SUN)):
        w=.196-.063*i
        box(c,0,.373,.475+.034*i,w,w,.05,pi/4)
    lathe(gold,0,.542,-.04,[(0,.248),(.105,.178),(.134,.213),(.204,.11),(.4,.007)],10)
    for j in range(3):
        lathe(RED,0,.648+j*.062,-.04,[(0,.15-j*.032),(.022,.15-j*.032)],9)
    save('tiger-mask')


def sash():
    form('932924',[(1.00,.29,.23,0),(1.13,.276,.216,0),(1.19,.27,.213,0)],16)
    for y in (1.007,1.159):
        band(gold,y,.294-(y-1)*.12,.234-(y-1)*.09,.023)
    for s in (-1,1):
        for j in range(3):
            box(INK,s*(.115+j*.041),1.094,.212-j*.015,.019,.119,.038,s*.38)
    for i,c in enumerate((gold,JADE,SUN)):
        size=.177-.054*i
        box(c,0,1.094,.25+.024*i,size,size,.031,pi/4)
    for s in (-1,1):
        lathe(RED,s*.08,.805,.258,[(0,.035),(.16,.018),(.216,.014)],7)
        lathe(SUN,s*.08,.94,.258,[(0,.026),(.043,.022)],7)
    save('tiger-sash')


def icons():
    for belt in (False,True):
        im=Image.new('RGBA',(144,144))
        d=ImageDraw.Draw(im)
        if belt:
            d.rounded_rectangle((6,39,138,104),18,'#'+RED,'#'+INK,6)
            for y in (46,95):
                d.line((18,y,126,y),'#'+SUN,5)
            for x in (26,39,106,119):
                d.line((x-6,54,x+4,89),'#'+INK,8)
        r=41 if belt else 64
        for scale,c in [(1,INK),(.89,SUN),(.77,RED),(.67,FIRE)]:
            d.regular_polygon((72,72,r*scale),8,rotation=22.5,fill='#'+c)
        for s in (-1,1):
            d.line((72+s*r*.15,71,72+s*r*.47,61),'#'+INK,10)
            d.ellipse((72+s*r*.19-10,79,72+s*r*.19+10,93),'#'+CREAM)
        d.polygon([(63,76),(81,76),(72,86)],'#'+INK)
        d.polygon([(72,42),(82,52),(72,62),(62,52)],'#'+JADE,'#'+SUN,2)
        im.resize((48,48),Image.Resampling.LANCZOS).save(OUT.parent/'ui'/('tiger-sash.png' if belt else 'tiger-seal.png'))


if __name__ == '__main__':
    plinth()
    mask()
    sash()
    icons()
