import { open } from 'node:fs/promises';
import { pipeline } from 'node:stream/promises';

// Always revalidate so editing a model or rebuilding Wasm only requires a refresh.
// Read metadata and bytes from the same file, even across an atomic replacement.
export async function serveAsset(req, res, path, type) {
  if (req.method !== 'GET' && req.method !== 'HEAD') {
    return res.writeHead(405, {Allow: 'GET, HEAD'}).end();
  }
  const file = await open(path, 'r');
  try {
    const info = await file.stat({bigint:true});
    if (!info.isFile()) throw Error('Not a file');
    const tag = '"' + [info.ino,info.size,info.mtimeNs,info.ctimeNs].map(n => n.toString(16)).join('-') + '"';
    const headers = {'Cache-Control':'private, no-cache', ETag:'W/' + tag};
    const matches = req.headers['if-none-match']?.split(',').some(raw => {
      const value = raw.trim();
      return value === '*' || value === tag || value === headers.ETag;
    });
    if (matches) return res.writeHead(304,headers).end();
    res.writeHead(200,{...headers,'Content-Type':type,'Content-Length':String(info.size)});
    if (req.method === 'HEAD') return res.end();
    await pipeline(file.createReadStream({autoClose:false}),res);
  } finally {
    await file.close();
  }
}
