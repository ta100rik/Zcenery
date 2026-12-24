import assert from 'node:assert/strict';
import { get } from 'node:http';
import { test } from 'node:test';
import { server } from '../src/main.ts';

test('The server: health, the pages and no way out of the website', async () => {
  await new Promise<void>((ok) => server.listen(0, '127.0.0.1', ok));
  const { port } = server.address() as { port: number };
  const at = (path: string) => fetch(`http://127.0.0.1:${port}${path}`);
  /** The status of `path` sent as it is: fetch would tidy up the dots first. */
  const raw = (path: string) => new Promise<number>((ok) => get({ host: '127.0.0.1', port, path }, (r) => { r.resume(); ok(r.statusCode!); }));
  try {
    assert.equal((await (await at('/api/health')).json()).ok, true);
    assert.equal((await at('/show-maker.html')).status, 200);
    assert.notEqual(await raw('/../../apps/server/package.json'), 200);
    assert.notEqual(await raw('/%2e%2e/%2e%2e/apps/server/package.json'), 200);
  } finally {
    server.close();
  }
});
