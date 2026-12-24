// The way back in for someone who lost their Google account: gives an account a new random password and takes
// the Google account off it. The password shows once, here; with it they link another Google account.
//   kubectl -n zcenery exec deploy/site -- node --experimental-strip-types --no-warnings=ExperimentalWarning src/unlock.ts <name>
//   kubectl -n zcenery rollout restart deploy/site    (the running site reads accounts only when it starts)
import { randomBytes, scryptSync } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const name = process.argv[2] || '';
if (!/^[a-z0-9][a-z0-9_-]{2,23}$/.test(name)) { console.error('Usage: unlock.ts <account name>'); process.exit(1); }
const file = join(process.env.LIBRARY_DIR || resolve(import.meta.dirname, '../library'), 'users', `${name}.json`);
const u = JSON.parse(readFileSync(file, 'utf8'));
const password = randomBytes(12).toString('base64url'), salt = randomBytes(16).toString('hex');
delete u.google;
writeFileSync(file, JSON.stringify({ ...u, salt, hash: scryptSync(password, salt, 64).toString('hex'), tokens: [] }));
console.log(`New password for ${name}: ${password}\nNow restart the site.`);
