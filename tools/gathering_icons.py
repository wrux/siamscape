"""Tool shop counters and matching inventory icons."""
from pathlib import Path
from PIL import Image, ImageDraw

from geometry import OUT, box, lathe, save, dark, wood, gold

TIERS=[
    ('forged','9badb3','ac3732'),('tempered','65778c','287993'),
    ('inlaid','da9243','2b8569'),('folded','bfd2d3','613875'),
    ('blue','4aa6e4','235381'),('meteor','b35b87','8d2945'),
    ('temple','f4c33f','167570')
]

for name in ('hatchet', 'pickaxe'):
    image = Image.new('RGBA', (32, 32))
    draw = ImageDraw.Draw(image)
    ink = '#261b22'
    draw.line((4,28,26,5), ink, 6)
    draw.line((4,28,26,5), '#985331', 4)
    draw.line((3,27,25,4), '#ffc46a', 1)
    for x in (6,8,17,19):
        draw.line((x-2,30-x,x+1,33-x), '#f2b32f', 2)
    if name == 'hatchet':
        draw.polygon([(9,2),(15,5),(22,6),(27,11),(22,16),(16,13),(7,12),(4,9)],'#76859a',ink)
        draw.polygon([(9,3),(11,5),(8,10),(6,9)],'#faeed4')
        draw.line((12,5,21,7,24,10),'#cde6ec')
        draw.line((9,11,16,12,22,15),'#41425c')
    else:
        draw.polygon([(5,3),(13,2),(20,4),(27,11),(30,17),(30,26),(26,19),(19,12),(11,6)],'#7b899e',ink)
        draw.line((9,3,14,3,19,5,26,12,29,19),'#e5f5f8')
        draw.polygon([(17,10),(21,5),(26,10),(22,15)],'#c18a3e',ink)
        draw.line((19,10,22,7),'#ffdd71')
    image.save(Path(__file__).resolve().parents[1]/'assets/ui'/f'{name}.png')

    # Tinted heads and grip wraps link each inventory icon to its shop pennant.
    for tier, metal, wrap in TIERS:
        upgraded=image.copy()
        for x in range(32):
            for y in range(32):
                rgba=image.getpixel((x,y))
                if rgba[:3] in ((118,133,154),(123,137,158)):
                    upgraded.putpixel((x,y),(*bytes.fromhex(metal),255))
                if rgba[:3]==(242,179,47):
                    upgraded.putpixel((x,y),(*bytes.fromhex(wrap),255))
        upgraded.save(OUT.parent/'ui'/f'{tier}-{name}.png')


def tool_counter(tier, metal, cloth):
    # Lacquer cabinet with a woven runner, stepped brass hardware and a silk pennant.
    for x in (-.69,.69):
        for z in (-.32,.32):
            lathe(dark,x,0,z,[(0,.12),(.17,.09),(.32,.13)],6)
    box(wood,0,.59,0,1.58,.82,.89)
    for y in (.23,.87,.98):
        box(dark,0,y,0,1.76,.1,1.)
        box(gold,0,y+.033,0,1.78,.022,1.01)
    for i in (-1,1):
        box(dark,i*.38,.55,.444,.69,.44,.044)
        box(cloth,i*.38,.55,.47,.61,.36,.018)
        box(gold,i*.38,.55,.49,.21,.21,.04,roll=.785)
        box(metal,i*.38,.55,.52,.11,.11,.05,roll=.785)
    box(cloth,0,1.036,0,1.55,.024,.86)
    for x in (-.52,.0,.52):
        box(dark,x,1.15,0,.11,.13,.8)
        box(metal,x,1.21,-.25,.41,.16,.21)
        box('fff3d4',x,1.29,-.24,.41,.025,.17)
        box(gold,x,1.16,.28,.14,.15,.11)
    lathe(wood,-.78,.98,-.36,[(0,.047),(1.74,.047)],7)
    lathe(gold,-.78,2.72,-.36,[(0,.08),(.08,.106),(.26,0)],7)
    box(gold,-.31,2.63,-.36,1.18,.046,.075)
    box(cloth,-.28,2.25,-.36,.77,.72,.045)
    for z in (-.39,-.33):
        box(gold,-.28,2.27,z,.4,.4,.014,roll=.785)
        box(metal,-.28,2.27,z,.27,.27,.018,roll=.785)
        box('fff1bb',-.28,2.27,z,.12,.12,.023,roll=.785)
    for i in range(5):
        box(gold,-.6+i*.16,1.87,-.36,.11,.14,.032,roll=.785)
    save('tool-'+tier)


for tier, metal, cloth in TIERS:
    tool_counter(tier, metal, cloth)


def work_tool(kind):
    # Long axis points forward from the animated grip. Contrasting metal edge
    # and lacquer stripes remain legible at the standard camera distance.
    box('8e4a2e',0,0,.24,.08,.09,.84)
    box('dc9756',0,.043,.26,.052,.012,.74)
    for z in (-.14,-.08,.17,.23,.47,.53):
        box('bd412b' if z<.3 else gold,0,0,z,.092,.101,.038)
    box('465664',0,0,.59,.14,.21,.15)
    if kind=='hatchet':
        box('8294a1',0,-.169,.59,.129,.23,.245,pitch=-.13)
        box('e6e9dc',0,-.291,.605,.118,.047,.275,pitch=-.13)
    else:
        for s in (-1,1):
            box('889ca5',0,s*.169,.56,.116,.23,.12,pitch=-s*.26)
            box('d7e4e5',0,s*.34,.482,.083,.167,.083,pitch=-s*.57)
    save('work-'+kind)


for kind in ('hatchet','pickaxe'):
    work_tool(kind)
