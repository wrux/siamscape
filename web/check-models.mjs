// Catch unreadable or empty scene files before the browser requests their chunks.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';

const base = new URL('../assets/models/', import.meta.url);
test('game models have a scene and nonempty mesh data', async t => {
  const files = (await readdir(base)).filter(name => name.endsWith('.glb'));
  assert.ok(files.length > 0);
  for (const name of files) {
    const data = await readFile(new URL(name, base));
    assert.equal(data.toString('ascii', 0, 4), 'glTF', name);
    assert.equal(data.readUInt32LE(4), 2, name);
    assert.equal(data.readUInt32LE(8), data.length, name);
    assert.equal(data.toString('ascii', 16, 20), 'JSON', name);
    const gltf = JSON.parse(data.toString('utf8', 20, 20 + data.readUInt32LE(12)));
    assert.ok(gltf.scenes?.[0]?.nodes?.length, name);
    assert.ok(gltf.meshes?.length, name);
    for (const mesh of gltf.meshes) {
      assert.ok(mesh.primitives.length, name);
      for (const p of mesh.primitives) {
        const position = gltf.accessors[p.attributes.POSITION];
        assert.ok(position.count >= 3, name + ' has no triangle');
        if (p.indices !== undefined) assert.ok(gltf.accessors[p.indices].count >= 3, name);
        for (const id of Object.values(p.attributes)) {
          assert.equal(gltf.accessors[id].count, position.count, name);
        }
      }
    }
  }
  t.diagnostic(files.length + ' GLB models checked');
});

async function geometry(file, visit) {
  const data = await readFile(new URL(file, base));
  const end = 20 + data.readUInt32LE(12);
  const doc = JSON.parse(data.toString('utf8', 20, end));
  const pos = doc.accessors[doc.meshes[0].primitives[0].attributes.POSITION];
  const view = doc.bufferViews[pos.bufferView];
  const vertices = new Set();
  const roots = new Set();
  for (let i = 0; i < pos.count; i++) {
    const at = end + 8 + (view.byteOffset ?? 0) + (pos.byteOffset ?? 0) + i*(view.byteStride ?? 12);
    if (visit) {
      const color = doc.accessors[doc.meshes[0].primitives[0].attributes.COLOR_0];
      assert.equal(color.bufferView, pos.bufferView);
      const rgb = at - (pos.byteOffset ?? 0) + color.byteOffset;
      visit(data.readFloatLE(at), data.readFloatLE(at+4), data.readFloatLE(at+8),
            data.toString('hex', rgb, rgb + 12));
    }
    const vertex = data.toString('hex', at, at + 12);
    vertices.add(vertex);
    if (data.readFloatLE(at + 4) <= 0) roots.add(vertex);
  }
  return {vertices, roots, height: pos.max[1]};
}

test('harvestable trees retain roots and distinct heights through camera and harvest changes', async () => {
  const trees = ['tamarind', 'grove-teak', 'paper-mulberry', 'wood-pine', 'wood-spirit', 'wood-padauk',
    'wood-tamarind', 'wood-ironwood', 'wood-agarwood', 'wood-rain', 'wood-old_teak'];
  const prefabs = await readFile(new URL('../definitions/prefabs.ron', base), 'utf8');
  for (const name of trees) {
    const row = prefabs.split('\n').find(line => line.includes('(id: "' + name + '",'));
    assert.ok(row?.includes('depleted_model: Some("models/' + name + '-stump.glb")'), name);
    assert.ok(row.includes('cutaway_model: Some("models/' + name + '-low.glb")'), name);
    const full = await geometry(name + '.glb');
    const living = await geometry(name + '-low.glb');
    const felled = await geometry(name + '-stump.glb');
    assert.ok(full.roots.size > 8, name);
    assert.deepEqual(living.roots, full.roots, name);
    assert.deepEqual(felled.roots, full.roots, name);
    assert.ok(felled.height < .65 && living.height > 1.2 && living.height < 1.8, name);
    assert.ok(full.height > living.height * 2, name);
  }
});

test('mining removes the exposed seam and preserves the underlying rock', async () => {
  const prefabs = await readFile(new URL('../definitions/prefabs.ron', base), 'utf8');
  const deposits = prefabs.split('\n').filter(s => /\(id: "(seam-[^"]+|ore-rock)",/.test(s));
  assert.ok(deposits.length >= 9);
  for (const row of deposits) {
    const model = row.match(/\bmodel: Some\("models\/([^"]+)"/)[1];
    const depleted = row.match(/depleted_model: Some\("models\/([^"]+)"/)[1];
    const full = await geometry(model);
    const empty = await geometry(depleted);
    assert.ok(full.height > empty.height + .35, model);
    for (const v of empty.vertices) assert.ok(full.vertices.has(v), model);
  }
});

test('road sections join with matching width, elevation and colour in both directions', async () => {
  const files = (await readdir(base)).filter(name => /^track-.*\.glb$/.test(name));
  assert.ok(files.length >= 6);
  let reference;
  for (const file of files) {
    const length = Number(file.match(/(\d+)\.glb$/)[1]);
    const start = new Map(), end = new Map();
    await geometry(file, (x,y,z,color) => {
      if (z === 0) start.set(x, [y,color]);
      if (z === length) end.set(-x, [y,color]);
    });
    assert.ok(start.size >= 8, file);
    reference ??= start;
    assert.deepEqual(start, reference, file + ' start');
    assert.deepEqual(end, reference, file + ' end');
    assert.ok(new Set([...end.values()].map(pair => pair[1])).size >= 3, file + ' lost its ruts');
  }
});

test('rice stubble and new shoots stay rooted in the harvested rows', async () => {
  async function planting(file) {
    const roots = new Map();
    const {height} = await geometry(file, (x,y,z) => {
      if (Math.abs(y-.078) > .00001) return;
      // Opposing blade corners average to the centre of each tuft.
      const key = [Math.round(x/.535+4.5), Math.round(z/.55+3.5)].join(',');
      const cluster = roots.get(key) ?? {x:0,z:0,count:0};
      cluster.x += x;
      cluster.z += z;
      cluster.count++;
      roots.set(key,cluster);
    });
    assert.equal(roots.size,80,file);
    for (const [key,p] of roots) roots.set(key,[p.x/p.count,p.z/p.count]);
    return {height,roots};
  }
  const ripe = await planting('rice-patch.glb');
  const cut = await planting('rice-stubble.glb');
  const growing = await planting('rice-shoots.glb');
  assert.ok(cut.height < .36 && growing.height > cut.height && growing.height <= .66);
  assert.ok(ripe.height > 1);
  for (const [key,[x,z]] of ripe.roots) {
    for (const stage of [cut,growing]) {
      const [u,v] = stage.roots.get(key);
      assert.ok(Math.hypot(x-u,z-v) < .00001, key);
    }
  }
});

test('hills meet the pasture along all four sides without moving the walkable slope', async () => {
  for (const [radius,top,height] of [[11,3,6],[16,4,10]]) {
    const vertices = new Map();
    await geometry('hillside-'+radius+'.glb', (x,y,z) => {
      vertices.set([x,z].join(','), [...(vertices.get([x,z].join(',')) ?? []),y]);
    });
    for (const sign of [-1,1]) {
      for (let i=0; i<=8; i++) {
        const r=radius-(radius-top)*i/8;
        for (let j=-8;j<=8;j++) {
          for (const point of [[sign*r,r*j/8],[r*j/8,sign*r]]) {
            const ys=vertices.get(point.join(','));
            assert.ok(ys?.includes(height*i/8),'missing slope at '+point);
            if (i===0) assert.ok(ys.some(y=>y<-.068),'gap at '+point);
          }
        }
      }
    }
  }
});

test('scenery crowns fit the camera boxes and leave rooted foliage in cutaway views', async () => {
  const prefabs = await readFile(new URL('../definitions/prefabs.ron', base),'utf8');
  for (const name of ['blossom-tree','coconut','young-palm','river-shade','dry-canopy','ridge-evergreen','hill-laurel','champa']) {
    const entry = prefabs.split(/\n\s*\(id: "/).find(row => row.includes('model: Some("models/'+name+'.glb")'));
    assert.ok(entry?.includes('cutaway_model: Some("models/'+name+'-low.glb")'),name);
    const boxes = entry.match(/sight_boxes: \[([^\]]+)\]/)[1]
      .match(/\([^)]+\)/g).map(box => box.slice(1,-1).split(',').map(Number));
    const full = await geometry(name+'.glb', (x,y,z) => {
      if (y<=1.7) return;
      assert.ok(boxes.some(([cx,base,cz,w,h,d]) => Math.abs(x-cx)<=w/2 && Math.abs(z-cz)<=d/2
        && y>=base && y<=base+h),name+' misses '+[x,y,z]);
    });
    const low = await geometry(name+'-low.glb');
    assert.ok(full.roots.size>8,name);
    assert.deepEqual(low.roots,full.roots,name);
    assert.ok(low.height>1 && low.height<1.7 && full.height>5,name);
  }
});

test('bamboo stays planted through cutaway, harvest and regrowth', async () => {
  const standing = await geometry('bamboo.glb');
  const low = await geometry('bamboo-low.glb');
  const cut = await geometry('cut-bamboo.glb');
  assert.equal(standing.roots.size,11*8,'eleven octagonal stems');
  assert.deepEqual(low.roots,standing.roots);
  assert.deepEqual(cut.roots,standing.roots);
  assert.ok(cut.height<.60 && low.height>1 && low.height<1.55 && standing.height>4);
  // Everything up to the first node must be present even on a harvested plant.
  for (const vertex of standing.vertices) {
    if (Buffer.from(vertex,'hex').readFloatLE(4)>.34) continue;
    assert.ok(low.vertices.has(vertex) && cut.vertices.has(vertex),vertex);
  }
});

test('Shell Bay Window has two grounded piers and a clear view beneath the span', async () => {
  const data = await readFile(new URL('sea-arch.glb', base));
  const end = 20 + data.readUInt32LE(12);
  const doc = JSON.parse(data.toString('utf8', 20, end));
  const mesh = doc.meshes[0].primitives[0];
  const pos = doc.accessors[mesh.attributes.POSITION];
  const ids = doc.accessors[mesh.indices];
  const view = doc.bufferViews[pos.bufferView];
  const start = end + 8 + (view.byteOffset ?? 0) + (pos.byteOffset ?? 0);
  const indices = end + 8 + (doc.bufferViews[ids.bufferView].byteOffset ?? 0) + (ids.byteOffset ?? 0);
  const width = ids.componentType === 5123 ? 2 : 4;
  const supports = new Set();
  let span = false;
  for (let i = 0; i < ids.count; i += 3) {
    const offsets = [i,i+1,i+2].map(j =>
      start + data.readUIntLE(indices+j*width,width)*(view.byteStride ?? 12));
    const y = offsets.map(at => data.readFloatLE(at+4));
    const z = offsets.map(at => data.readFloatLE(at+8));
    if (Math.min(...y) < 0) supports.add(Math.sign(z[0]));
    if (Math.min(...z) > 2 || Math.max(...z) < -2) continue;
    if (Math.max(...y) <= .05) continue; // Surface foam
    assert.ok(Math.min(...y) > 4.05, 'rock intrudes into the four-metre window');
    if (Math.min(...z) <= 0 && Math.max(...z) >= 0) span = true;
  }
  assert.deepEqual(supports, new Set([-1,1]));
  assert.ok(span);
});

test('rock shelves stay in place as island crowns cut away', async () => {
  const prefabs = await readFile(new URL('../definitions/prefabs.ron', base), 'utf8');
  const world = await readFile(new URL('../definitions/world.ron', base), 'utf8');
  for (const name of ['coral-stack','coral-skerry','gulf-saddle','gulf-ridge']) {
    const entry = prefabs.split('\n').find(line => line.includes('id: "'+name+'"'));
    assert.ok(entry?.includes('cutaway_model: Some("models/'+name+'-low.glb")'),name);
    const [,w,h,d] = entry.match(/sight_boxes: \[\(0\.,0\.,0\.,([\d.]+),([\d.]+),([\d.]+)\)/);
    const full = await geometry(name+'.glb', (x,y,z) => {
      assert.ok(Math.abs(x)<=w/2 && Math.abs(z)<=d/2 && y<=Number(h),name+' '+[x,y,z]);
    });
    const low = await geometry(name+'-low.glb');
    assert.ok(low.roots.size>100 && low.height<=.53 && full.height>4,name);
    assert.deepEqual(low.roots,full.roots,name);
    for (const vertex of low.vertices) assert.ok(full.vertices.has(vertex),name);
    const placements = world.split('\n').filter(line=>line.includes('prefab: "'+name+'"'));
    assert.ok(placements.length>0);
    if (name.startsWith('gulf-')) {
      for (const line of placements) {
        assert.ok(line.includes('collision_radius: 0.0'),line);
        assert.ok(Number(line.match(/position: \([^,]+,[^,]+,([^)]+)\)/)[1])>=295,line);
      }
    }
  }
});

test('Pak Nam mangrove keeps its trunk and all prop roots in the cutaway', async () => {
  const full = await geometry('tidal-mangrove.glb');
  const low = await geometry('tidal-mangrove-low.glb');
  assert.deepEqual(low.roots, full.roots);
  assert.ok(low.roots.size>=11*2*4+6);
  assert.ok(low.height>1.35 && low.height<=1.48 && full.height>4);
});

test('lower river and western canal meet across streamed chunk boundaries', async () => {
  const world = await readFile(new URL('../definitions/world.ron', base),'utf8');
  const rows = world.split('\n').filter(line => /prefab: "(lower-phraya|western-canal)-/.test(line));
  for (const boundary of [-64,64,192]) {
    const banks = [];
    for (const line of rows) {
      const [x,,z] = line.match(/position: \(([^)]+)\)/)[1].split(',').map(Number);
      const name = line.match(/prefab: "([^"]+)"/)[1];
      const edge = new Set();
      await geometry(name+'.glb',(u,h,v,color) => {
        if (Math.abs(z+v-boundary)<.0001)
          edge.add([(x+u).toFixed(4),h.toFixed(5),color].join('/'));
      });
      if (edge.size) banks.push(edge);
    }
    assert.equal(banks.length,2,'missing reach at '+boundary);
    assert.equal(banks[0].size,17);
    assert.deepEqual(banks[0],banks[1],'river seam at '+boundary);
  }
});

test('raised houses retain the same foundations, deck and stairs in camera cutaways', async () => {
  const prefabs = await readFile(new URL('../definitions/prefabs.ron', base),'utf8');
  for (const name of ['teak','river']) {
    const entry = prefabs.split(/\n\s*\(id: "/).find(row => row.includes('model: Some("models/'+name+'.glb")'));
    assert.ok(entry.includes('cutaway_model: Some("models/'+name+'-low.glb")'));
    const boxes = entry.match(/sight_boxes: \[([^\]]+)\]/)[1]
      .match(/\([^)]+\)/g).map(box => box.slice(1,-1).split(',').map(Number));
    const full = await geometry(name+'.glb',(x,y,z) => {
      if (y<=1.35) return;
      if (z>2.7 && y>4.43-(z-2.59)*Math.tan(.36)+.071)
        assert.fail(name+' timber through porch roof '+[x,y,z]);
      assert.ok(boxes.some(([cx,base,cz,w,h,d]) => Math.abs(x-cx)<=w/2 && Math.abs(z-cz)<=d/2
        && y>=base && y<=base+h),name+' sight box misses '+[x,y,z]);
    });
    const low = await geometry(name+'-low.glb');
    assert.deepEqual(full.roots,low.roots);
    assert.equal(low.roots.size,8*4,'eight pier footings');
    assert.ok(low.height<=1.35 && low.height>1.11);
    let supports=0;
    for (const vertex of low.vertices) {
      const p=Buffer.from(vertex,'hex');
      const x=p.readFloatLE(0),y=p.readFloatLE(4),z=p.readFloatLE(8);
      if (y<1.115 || Math.abs(x)>2 || Math.abs(z)>1.8)
        assert.ok(full.vertices.has(vertex),'shifted deck or stairs in '+name);
      if (Math.abs(y-1.07)<.001) supports++;
    }
    assert.equal(supports,8*4,'all eight posts must reach the deck');
  }
});

test('Saen Pung keeps the five-unit walkway clear in both camera states', async () => {
  for (const suffix of ['', '-low']) {
    const edges = new Set();
    const {height} = await geometry('lanna-saen-pung'+suffix+'.glb', x => {
      assert.ok(Math.abs(x-1.5) >= 2.5, 'wall projects into the lane');
      if (Math.abs(x-1.5) < 2.55) edges.add(Math.sign(x-1.5));
    });
    assert.equal(edges.size, 2);
    assert.ok(suffix ? height < 1 : height > 5);
  }
});

test('Bagan temples share their cutaway steps and stay within the collision footprint', async () => {
  const heights = [];
  for (const model of ['ochre-ivory-hall','ochre-red-terraces']) {
    const full = await geometry(model+'.glb',(x,y,z) => {
      assert.ok(Math.hypot(x,z) < 4.6,model);
    });
    const cut = await geometry(model+'-low.glb');
    assert.deepEqual(cut.roots,full.roots);
    assert.ok(cut.height > .7 && cut.height < .8);
    for (const vertex of cut.vertices) assert.ok(full.vertices.has(vertex));
    heights.push(full.height);
  }
  assert.ok(heights[0] > 13 && heights[1] > 8 && heights[1] < 9);
});

test('Kolae paint variants share a hull with raised ends and a submerged keel', async () => {
  const hulls = [];
  const paints = [];
  for (const name of ['kolae-indigo','kolae-jade']) {
    const colours = new Set();
    const tips = new Set();
    let keel = false;
    const hull = await geometry(name+'.glb',(x,y,z,color) => {
      colours.add(color);
      if (y>3 && Math.abs(x)>4) tips.add(Math.sign(x));
      if (y<-.3 && Math.abs(x)<1) keel = true;
    });
    assert.equal(tips.size,2,name);
    assert.ok(keel,name);
    hulls.push(hull.vertices);
    paints.push(colours);
  }
  assert.deepEqual(hulls[0],hulls[1]);
  assert.notDeepEqual(paints[0],paints[1]);
});

test('Lotus Hall keeps its porch under the eaves and steps visible in cutaway', async () => {
  const sides = new Set();
  const full = await geometry('khan-lotus-hall.glb',(x,y,z) => {
    if (Math.abs(x)<2 || Math.abs(x)>3 || Math.abs(z)<3.8 || Math.abs(z)>4.35) return;
    const t=Math.abs(x)/4.09;
    const roof=6.86-4.84*(1.58*t-.58*t*t);
    assert.ok(y<=roof+.07,'column or wall above the outer roof');
    if (y>1 && y<roof-.2) sides.add([Math.sign(x),Math.sign(z)].join(','));
  });
  assert.equal(sides.size,4);
  const flowers = [-2.42,0,2.42].map(z => ({z, colors:new Set()}));
  const cut = await geometry('khan-lotus-hall-low.glb',(x,y,z,color) => {
    if (y < .79 || Math.abs(x)>1.25) return;
    for (const flower of flowers) {
      if (Math.abs(z-flower.z)<1.2) flower.colors.add(color);
    }
  });
  for (const flower of flowers) assert.ok(flower.colors.size>=4,'missing lotus inlay at '+flower.z);
  assert.deepEqual(cut.roots,full.roots);
  assert.ok(full.height>9.6 && cut.height<.8 && cut.height>.74);
  for (const vertex of cut.vertices) assert.ok(full.vertices.has(vertex));
});

test('Phousi slopes reach every level of both stairs and the summit survives cutaway', async () => {
  const quadrants = Array.from({length:4},()=>new Set());
  const steps = [new Set(),new Set()];
  await geometry('phousi.glb',(x,y,z)=>{
    const radius=Math.max(Math.abs(x),Math.abs(z));
    if (radius>=6 && radius<=22 && Math.abs(y-(22-radius)*.625)<.0001) {
      const side=Math.abs(x)>Math.abs(z) ? (x<0?0:1) : (z<0?2:3);
      quadrants[side].add(radius);
    }
    if (Math.abs(x)<1 && Math.abs(z)>6 && Math.abs(z)<22) {
      const step=Math.round((Math.abs(z)-6)/.4)-1;
      if (Math.abs(y-(10.029-step*.25))<.001) steps[z<0?0:1].add(step);
    }
  });
  for (const face of quadrants) {
    for(let r=6;r<=22;r++) assert.ok(face.has(r),'missing hillside ring '+r);
  }
  for (const side of steps) {
    for (let i=0;i<40;i++) assert.ok(side.has(i),'missing stair tread '+i);
  }
  const full=await geometry('phousi-spire.glb');
  const low=await geometry('phousi-spire-low.glb');
  assert.deepEqual(low.roots,full.roots);
  assert.ok(full.height>9 && low.height<1.3);
});

test('Shan Ridge cliff cutaways preserve the scree around each base', async () => {
  for (const i of [0,1]) {
    const full=await geometry('shan-crag-'+i+'.glb');
    const low=await geometry('shan-crag-'+i+'-low.glb');
    assert.ok(full.height>7 && low.height<1.21 && low.height>.8);
    assert.ok(low.roots.size>40);
    for (const vertex of low.vertices) assert.ok(full.vertices.has(vertex));
  }
});

test('Yo Yak mesh skims the water at rest and clears the deck during a lift', async () => {
  const prefs=await readFile(new URL('../definitions/prefabs.ron',base),'utf8');
  const spec=prefs.split('\n').find(line=>line.includes('id: "yo-yak"'));
  const [,y,length,rest,raised]=spec.match(/pivot: \([^,]+,([\d.]+),[^)]+\), length: ([\d.]+), rest: ([\d.]+), raised: ([\d.]+)/).map(Number);
  const low=y+length*Math.sin(rest), high=y+length*Math.sin(raised);
  const tips=new Set();
  let bottom=Infinity;
  await geometry('yo-mesh.glb',(x,h,z)=>{
    bottom=Math.min(bottom,h);
    if(Math.abs(x)>3.12 && Math.abs(z)>3.12) tips.add(Math.sign(x)+','+Math.sign(z));
  });
  assert.equal(tips.size,4);
  assert.ok(bottom+low>.01 && bottom+low<.13);
  assert.ok(bottom+high>2);
  await geometry('yo-arm.glb',(x,h)=>{
    assert.ok(y+Math.sin(raised)*x+Math.cos(raised)*h>.29);
  });
  const full=await geometry('yo-yak.glb');
  const empty=await geometry('yo-rest.glb');
  assert.deepEqual(full.roots,empty.roots);
});

test('Suthep keeps four parasols above the plinth and the ascent clear', async () => {
  const corners = new Set();
  const full = await geometry('suthep-chedi.glb', (x,y,z) => {
    if (y<1.8) assert.ok(Math.hypot(x,z)<=3.1,'solid base outside walking obstacle');
    if (y>3.6 && y<4.5 && Math.abs(x)>1.5 && Math.abs(z)>1.5)
      corners.add([Math.sign(x),Math.sign(z)].join(','));
  });
  const cut = await geometry('suthep-chedi-low.glb');
  assert.equal(corners.size,4);
  assert.ok(full.height>9 && cut.height>.9 && cut.height<1);
  assert.deepEqual(cut.roots,full.roots);
  for (const vertex of cut.vertices) assert.ok(full.vertices.has(vertex));
  const steps = new Set();
  await geometry('doi-ascent.glb',(x,y,z) => {
    if (x>6 && x<32 && Math.abs(z)<1.7 && Math.abs(y-(32-x)*30/26)<.5)
      steps.add(Math.round((y-.29)/.3));
  });
  assert.ok(steps.size>=100);
});

test('Palm Sugar Lane has a clear work area and rooted cutaway posts', async () => {
  const posts=new Set();
  const roof=await geometry('palm-lane-shade.glb',(x,y,z)=>{
    if (y<0) posts.add([Math.sign(x), Math.sign(z)].join(','));
    if (Math.abs(x)<4.05) assert.ok(y>2.5,'canopy intersects a rack or the copper pan');
  });
  const cut=await geometry('palm-lane-shade-low.glb');
  assert.equal(posts.size,4);
  assert.deepEqual(cut.roots,roof.roots);
  assert.ok(roof.height>4 && cut.height>.33 && cut.height<.4);
  const crops=await geometry('sesame-rows.glb');
  assert.ok(crops.height>1 && crops.height<1.25);
});

test('sesame stubble, new shoots and ripe stems align with the same furrows', async () => {
  const heights=[];
  for (const name of ['sesame-stubble','sesame-shoots','sesame-bed']) {
    const rows=new Set();
    const model=await geometry(name+'.glb',(x,y,z)=>{
      assert.ok(Math.abs(x)<2 && Math.abs(z)<2.25, name+' extends beyond the bed');
      if (y<.08) rows.add(Math.round(z/.86));
    });
    assert.deepEqual([...rows].sort((a,b)=>a-b),[-2,-1,0,1,2]);
    heights.push(model.height);
  }
  assert.ok(heights[0]<.25 && heights[1]>.4 && heights[1]<.56 && heights[2]>1);
});
