"""Draw the detailed travel layer from world geometry, without baked interaction dots."""
from random import Random
from PIL import Image, ImageDraw

class TerrainChart:
    def __init__(self):
        # 96 world units of overscan on each edge for the local map.
        self.pad = 192
        self.sites = []
        self.image = Image.new('RGB', (1792+2*self.pad, 2816+2*self.pad), '#354736')
        self.draw = ImageDraw.Draw(self.image)
        self.rng = Random(822)
        self.groves = []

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
        if c in ('ffdc57','ffce44'):
            self.sites.append((i,j))
            return
        d=self.draw
        if c in ('eda938','ffd36a'):
            for n,color in [(9,'#613621'),(7,'#db8637'),(5,'#ffcf57'),(3,'#a05c20')]:
                d.polygon([(i-n,j),(i,j-n),(i+n,j),(i,j+n)],color)
            d.ellipse((i-2,j-2,i+2,j+2),'#fff2a8')
        else:
            self.groves.append((i,j,round(r*2)))

    def save(self,path,local_path):
        d=self.draw
        for i,j,r in sorted(self.groves,key=lambda p:p[1]):
            d.ellipse((i-r+1,j-r+2,i+r+1,j+r+2),'#344f33')
            d.ellipse((i-r,j-r,i+r,j+r),'#386137','#284531')
            d.ellipse((i-r+1,j-r+1,i+r-2,j+r-3),self.rng.choice(['#5b883f','#547636','#628641']))
            d.arc((i-r+2,j-r+2,i+r-2,j+r-2),195,305,'#a7b55d')
        p=self.pad
        self.image.crop((p,p,self.image.width-p,self.image.height-p)).save(path)
        for x,y in self.sites:
            d.ellipse((x-3,y-3,x+3,y+3),'#ffcc48','#55321d')
            d.line((x-1,y-1,x+1,y-1),'#fff8b3')
        self.image.save(local_path)
