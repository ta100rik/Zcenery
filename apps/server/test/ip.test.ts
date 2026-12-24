import assert from 'node:assert/strict';
import type { IncomingMessage } from 'node:http';
import { test } from 'node:test';
import { ip } from '../src/main.ts';

const req = (xff: string | undefined, remote = '10.42.0.5') =>
  ({ headers: xff === undefined ? {} : { 'x-forwarded-for': xff }, socket: { remoteAddress: remote } }) as unknown as IncomingMessage;

test('without TRUST_PROXY the socket address counts, whatever the header says', () => {
  delete process.env.TRUST_PROXY;
  assert.equal(ip(req('203.0.113.9')), '10.42.0.5');
});

test('behind Traefik the last X-Forwarded-For entry counts, so a forged first entry does not', () => {
  process.env.TRUST_PROXY = '1';
  assert.equal(ip(req('203.0.113.9')), '203.0.113.9');
  assert.equal(ip(req('1.2.3.4, 203.0.113.9')), '203.0.113.9');
  assert.equal(ip(req(undefined)), '10.42.0.5');
  delete process.env.TRUST_PROXY;
});
