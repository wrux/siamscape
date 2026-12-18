"""Run with python3 tools/test_charts.py after the regional build."""
import re
import unittest
from PIL import Image, ImageChops
from chart_terrain import TerrainChart
from chart_relief import plot
from geometry import OUT
from geography import banks, islands, KHAN, MEKONG, khan_fork
from phraya import CANAL, LOWER, BRIDGES


class ChartTests(unittest.TestCase):
    def test_map_and_minimap_share_world_coordinates(self):
        with Image.open(OUT.parent/'ui/terrain.png') as terrain, Image.open(OUT.parent/'ui/region.png') as local:
            self.assertEqual(terrain.size, (1792,2816))
            self.assertEqual(local.size, (2176,3200))
            self.assertIsNone(ImageChops.difference(terrain,local.crop((192,192,1984,3008))).getbbox())

    def test_khan_opens_into_mekong_without_a_sand_line(self):
        fork=khan_fork()
        self.assertAlmostEqual(banks(KHAN,fork)[0],banks(MEKONG,fork)[1])
        with Image.open(OUT.parent/'ui/terrain.png') as terrain:
            for z in range(KHAN[0][0],int(fork)-1):
                x=banks(KHAN,z)[0]
                red,_,blue=terrain.getpixel((round(2*(x+576)),2*(z+832)))
                self.assertGreater(blue,red,(x,z))

    def test_suthep_grove_follows_the_slope_and_maps_every_pine(self):
        world=(OUT.parent/'definitions/world.ron').read_text()
        rows=re.findall(r'id: "suthep_pine_\d+".*?position: \(([^)]+)\)',world)
        self.assertEqual(len(rows),3)
        with Image.open(OUT.parent/'ui/terrain.png') as terrain:
            for row in rows:
                x,y,z=map(float,row.split(','))
                self.assertGreater(z+513,4)
                self.assertAlmostEqual(y,30*(32-max(abs(x+339),abs(z+513)))/26,places=3)
                pixel=terrain.getpixel((round((x+576)*2),round((z+832)*2)))
                self.assertEqual(pixel,(49,103,75))

    def test_sesame_fields_do_not_extend_into_hills(self):
        world=(OUT.parent/'definitions/world.ron').read_text()
        plots=re.findall(r'prefab: "sesame-rows", position: \(([^,]+),[^,]+,([^)]+)\)',world)
        hills=re.findall(r'center: \(([^,]+),([^)]+)\), radius: ([\d.]+)',world)
        self.assertEqual(len(plots),4)
        self.assertTrue(hills)
        with Image.open(OUT.parent/'ui/terrain.png') as terrain:
            for x,z in plots:
                x,z=float(x),float(z)
                for a,b,r in hills:
                    self.assertGreaterEqual(max(abs(x-float(a))-4,abs(z-float(b))-2.25),float(r))
                self.assertEqual(terrain.getpixel((round(2*(x+576)),round(2*(z+832)))),(167,173,70))

    def test_saen_pung_bridge_and_moat(self):
        with Image.open(OUT.parent/'ui/terrain.png') as terrain:
            for z in range(-478,-471):
                for x in (-276,-271,-266):
                    red,_,blue = terrain.getpixel((2*(x+576),2*(z+832)))
                    self.assertEqual(red>blue,x==-271,(x,z))

    def test_phraya_corridor_on_the_terrain_chart(self):
        with Image.open(OUT.parent/'ui/terrain.png') as terrain:
            for path in [CANAL,LOWER]:
                for z in range(path[0][0]+2,path[-1][0]-1):
                    if any(abs(z-b)<=3 for b,_,_ in BRIDGES):
                        continue
                    x = sum(banks(path,z))/2
                    red,green,blue = terrain.getpixel((round(2*(x+576)),2*(z+832)))
                    self.assertGreater(blue,red,(x,z))
            for z,x,width in BRIDGES:
                red,_,blue = terrain.getpixel((2*(x+576),2*(z+832)))
                self.assertGreater(red,blue,(x,z))

    def test_phraya_does_not_flood_houses_or_interaction_anchors(self):
        checked = set()
        for row in (OUT.parent/'definitions/world.ron').read_text().splitlines():
            if 'interaction: Some(' not in row and 'prefab: "canal_stilt_house"' not in row:
                continue
            position = re.search(r'position: \(([^,]+),[^,]+,([^)]+)\)',row)
            if not position:
                continue
            x,z = float(position[1]),float(position[2])
            reach = banks(CANAL,z) or banks(LOWER,z)
            if reach:
                self.assertFalse(reach[0]<x<reach[1],row)
                checked.add(row.split('"')[1])
        self.assertTrue({'estuary_crab_0','estuary_crab_1','estuary_hearth'} <= checked)

    def test_jetty_faces_water(self):
        chart = TerrainChart()
        before = chart.image.copy()
        chart.dot(0,0,2,'b96b36')
        self.assertIsNone(ImageChops.difference(before,chart.image).getbbox())
        plot(chart,['(prefab: "jetty-mud_crab", position: (0.,0.,0.), yaw: 1.5708)'])
        i,j = chart.xy(0,0)
        l,t,r,b = ImageChops.difference(before,chart.image).getbbox()
        self.assertLess(t,j-2)
        self.assertLessEqual(b,j+2)
        self.assertTrue(l<=i<r)

    def test_each_island_has_a_projected_shore_and_canopy(self):
        with Image.open(OUT.parent/'ui/terrain.png') as terrain:
            for kind,x,z,_,_ in islands():
                with self.subTest(kind=kind,x=x,z=z):
                    i,j = 2*(x+576),2*(z+832)
                    area = terrain.crop((i-12,j-12,i+13,j+13))
                    colors = {rgb for count,rgb in area.getcolors(625)}
                    self.assertIn((217,197,135),colors)
                    self.assertTrue(colors.intersection({(137,166,76),(75,120,61)}))

    def test_tree_positions_come_from_final_objects(self):
        chart = TerrainChart()
        before = chart.image.copy()
        chart.dot(20,20,3,'385736')
        plot(chart,['(prefab: "tree", position: (1.,0.,2.))',
                    '(prefab: "merchant", position: (12.,0.,12.))'])
        i,j = chart.xy(1,2)
        self.assertEqual(ImageChops.difference(before,chart.image).getbbox(),(i-5,j-5,i+7,j+8))


if __name__=='__main__':
    unittest.main()
