"""Bake large scenery footprints without loading GLBs in the game client."""
from math import ceil, floor
from pathlib import Path
import json
import re
import struct
import argparse


def footprint(path):
    # Our scenery exporter writes one mesh in local coordinates. Read only
    # the JSON chunk, leaving the vertex buffers and texture data on disk.
    with path.open('rb') as model:
        magic, version, _, size, kind = struct.unpack('<4sIII4s', model.read(20))
        if (magic, version, kind) != (b'glTF', 2, b'JSON'):
            raise ValueError(f'Invalid GLB header in {path}')
        doc = json.loads(model.read(size))
    positions = [doc['accessors'][p['attributes']['POSITION']]
                 for mesh in doc['meshes'] for p in mesh['primitives']]
    return [floor(min(a['min'][i] for a in positions)*2)/2 for i in (0,2)] + [
        ceil(max(a['max'][i] for a in positions)*2)/2 for i in (0,2)]


def bake(world, assets):
    world = re.sub(r'    // BEGIN REGION stream_bounds\n.*?    // END REGION\n', '', world, flags=re.S)
    rows = []
    for path in sorted((assets/'models').glob('*.glb')):
        bounds = footprint(path)
        # The runtime already allows six metres around all small props.
        if any(abs(v)>6 for v in bounds):
            rows.append(f'        "models/{path.name}": ({", ".join(map(str,bounds))}),')
    block = ['    // BEGIN REGION stream_bounds', '    stream_bounds: {',
             *rows, '    },', '    // END REGION', '']
    return world.replace('    station_groups: [', '\n'.join(block)+'    station_groups: [', 1)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='fail if the baked bounds are stale')
    args = parser.parse_args()
    assets = Path(__file__).resolve().parents[1]/'assets'
    world = assets/'definitions/world.ron'
    original = world.read_text()
    updated = bake(original, assets)
    if original != updated:
        if args.check:
            raise SystemExit('Stale scenery bounds. Run python3 tools/stream_bounds.py')
        world.write_text(updated)
