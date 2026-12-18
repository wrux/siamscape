"""Draw the detailed travel layer from world geometry, without baked interaction dots."""
from random import Random
from PIL import Image, ImageDraw

class TerrainChart:
    def __init__(self):
        # 96 world units of overscan on each edge for the local map.
        self.pad = 192
        self.image = Image.new('RGB', (1792+2*self.pad, 2816+2*self.pad), '#354736')
        self.draw = ImageDraw.Draw(self.image)
        self.rng = Random(822)

    def xy(self, x, z):
        return self.pad+round(2*(x+576)), self.pad+round(2*(z+832))

    def road(self, x, z, end_x, end_z):
        pts = [self.xy(x,z), self.xy(end_x,end_z)]
        for width, color in [(12,'#88663e'), (10,'#d1a668'), (6,'#e9c586')]:
            self.draw.line(pts, fill=color, width=width)

    def rect(self, x, z, r, b, c):
        l,t = self.xy(x,z)
        u,v = self.xy(r,b)
        d = self.draw
        if c in ('337e87','337982'):
            d.rectangle((l,t,u,v), '#40878d', '#27575a', 2)
            d.rectangle((l+2,t+2,u-2,v-2), outline='#86b8a6')
            for _ in range((u-l)*(v-t)//46):
                i=self.rng.randint(l+3,u-5)
                j=self.rng.randint(t+3,v-3)
                d.line((i,j,i+2,j), '#66a9a1')
        elif c in ('945a32','874732','864531','985235','8f382c','ad6835'):
            d.rectangle((l+1,t+2,u+1,v+2),'#593f33')
            d.rectangle((l,t,u,v),'#84432c','#4b3022')
            mid=(v+t)//2
            d.rectangle((l+1,t+1,u-1,mid),'#c46a38')
            for i in range(l+2,u,3):
                d.line((i,t+1,i,v-1),'#a65833')
            d.line((l,mid,u,mid),'#f5b952')
        elif c in ('cd9848','b87b4e'):
            d.rectangle((l,t,u,v),'#e4ae69','#623823')
            if u-l>v-t:
                for i in range(l+2,u,3): d.line((i,t+1,i,v-1),'#ad6d42')
            else:
                for j in range(t+2,v,3): d.line((l+1,j,u-1,j),'#ad6d42')
        elif c=='6c8738':
            for inset,color in enumerate(['#54673a','#667e3a','#7e9040','#9a9d53','#adb85e']):
                n=inset*7
                d.rounded_rectangle((l+n,t+n,u-n,v-n),8,color,'#536337')
            d.rectangle(((l+u)//2-3,(t+v)//2,(l+u)//2+3,v),'#ebc386')
        else:
            d.rectangle((l,t,u,v),'#'+c)
            if c in ('95af47','d5b344'):
                for j in range(t+2,v,4): d.line((l,j,u,j),'#807637')
            if c=='923926':
                d.rectangle((l,t,u,v),'#a24327','#592a1a')
            if c in ('547445','59804a','717945','a78053'):
                for _ in range(360):
                    i,j=self.rng.randint(l,u),self.rng.randint(t,v)
                    d.line((i,j,i+self.rng.randint(1,4),j),self.rng.choice(['#899058','#667344']))

    def dot(self,x,z,r,c):
        i,j=self.xy(x,z)
        # Only illustrated shrine symbols are baked at design time. The
        # final placement pass draws vegetation, and Bevy owns live markers.
        if c not in ('eda938','ffd36a'):
            return
        d=self.draw
        for n,color in [(9,'#613621'),(7,'#db8637'),(5,'#ffcf57'),(3,'#a05c20')]:
            d.polygon([(i-n,j),(i,j-n),(i+n,j),(i,j+n)],color)
        d.ellipse((i-2,j-2,i+2,j+2),'#fff2a8')

    def save(self,path,local_path):
        p=self.pad
        self.image.crop((p,p,self.image.width-p,self.image.height-p)).save(path)
        self.image.save(local_path)
