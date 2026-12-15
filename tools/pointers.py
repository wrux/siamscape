"""Draw the game pointer, gloved hand and click indicators at their native pixel sizes."""
from pathlib import Path
from PIL import Image, ImageDraw

out = Path(__file__).resolve().parents[1] / 'assets/ui'
ink = '#211519'
cream = '#fff4d0'
brass = '#cf8026'
gold = '#ffcb50'
teal = '#1aa6a2'

def outlined(image, name):
    # Pixel-wide silhouette against both light paving and dark foliage.
    final = Image.new('RGBA',image.size)
    for offset in [(1,2),(-1,0),(0,1),(0,-1),(1,0)]:
        final.paste(ink, offset, image.getchannel('A'))
    final.alpha_composite(image)
    final.save(out / (name+'.png'))

arrow = Image.new('RGBA',(28,32))
d = ImageDraw.Draw(arrow)
d.polygon([(2,2),(23,17),(15,18),(20,26),(15,29),(10,20),(5,26)],brass)
d.polygon([(2,2),(21,16),(13,17),(18,26),(16,27),(10,17),(6,23)],gold)
d.polygon([(2,2),(10,16),(6,22)],cream)
d.polygon([(5,6),(19,15),(12,15)],'#fff7bf')
d.polygon([(10,12),(14,16),(11,20),(7,16)],ink)
d.polygon([(10,13),(13,16),(11,19),(8,16)],teal)
d.point((10,15),'white')
outlined(arrow,'cursor')

hand = Image.new('RGBA',(32,32))
d = ImageDraw.Draw(hand)
d.polygon([(5,16),(8,14),(12,17),(12,3),(13,2),(16,2),(17,3),(17,10),(21,10),
           (22,11),(25,11),(28,14),(28,21),(25,26),(13,26),(6,19)],'#d6a36c')
d.polygon([(6,16),(8,15),(13,19),(13,4),(14,3),(16,3),(16,12),(23,12),(26,14),
           (26,20),(23,24),(14,24)],cream)
d.line([(14,5),(14,15)],'white',2)
for x,y in [(17,10),(21,11),(25,13)]:
    d.line([(x,y),(x,17)],'#704332')
d.rectangle((12,24,26,29),ink)
d.rectangle((13,25,25,28),gold)
d.line([(13,28),(25,28)],brass)
d.polygon([(19,24),(22,26),(19,29),(16,26)],'#0b5954')
d.rectangle((18,25,20,27),teal)
d.point((19,25),'white')
outlined(hand,'cursor-use')

for name,base,highlight in [('walk','white','#e4f5ff'),('use','#fb2427','#ff8e52')]:
    mark=Image.new('RGBA',(32,32))
    d=ImageDraw.Draw(mark)
    for width,color in [(8,ink),(5,base)]:
        for y in [6,25]:
            d.line([(6,y),(25,31-y)],color,width)
    for x in [6,25]:
        for y in [6,25]:
            d.rectangle((x-1,y-1,x+1,y+1),highlight)
    mark.save(out / ('click-'+name+'.png'))
