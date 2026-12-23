#!/usr/bin/env node
/**
 * Fail if an already-released SQLx migration file was edited or checked out
 * with CR/CRLF. SQLx stores SHA-384 of the raw SQL bytes in _sqlx_migrations.
 */
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';

const root = process.cwd();
const migrationsDir = path.join(root, 'migrations');
const lockPath = path.join(migrationsDir, 'released-checksums.json');

let errors = 0;
function fail(msg) {
  console.error(`[check-migration-checksums] FAIL: ${msg}`);
  errors++;
}

if (!fs.existsSync(lockPath)) {
  fail(`missing ${path.relative(root, lockPath)}`);
  process.exit(1);
}

const lock = JSON.parse(fs.readFileSync(lockPath, 'utf8'));
if (lock.algorithm !== 'sha384' || !lock.migrations || typeof lock.migrations !== 'object') {
  fail('released-checksums.json must declare algorithm=sha384 and a migrations map');
  process.exit(1);
}

const sqlFiles = fs
  .readdirSync(migrationsDir)
  .filter((name) => name.endsWith('.sql'))
  .sort();

if (sqlFiles.length === 0) {
  fail('no migrations/*.sql files found');
}

for (const name of sqlFiles) {
  const filePath = path.join(migrationsDir, name);
  const bytes = fs.readFileSync(filePath);
  if (bytes.includes(0x0d)) {
    fail(`${name} contains CR (0x0D); migration files must use LF only`);
  }
}

for (const [name, expected] of Object.entries(lock.migrations)) {
  const filePath = path.join(migrationsDir, name);
  if (!fs.existsSync(filePath)) {
    fail(`released migration ${name} is missing`);
    continue;
  }
  const bytes = fs.readFileSync(filePath);
  const actual = crypto.createHash('sha384').update(bytes).digest('hex');
  if (actual !== expected) {
    fail(
      `${name} checksum changed (expected ${expected}, got ${actual}). Restore the released bytes and put schema changes in a new migration.`,
    );
  }
}

if (errors > 0) {
  console.error(`[check-migration-checksums] Failed with ${errors} error(s).`);
  process.exit(1);
}

console.log(
  `[check-migration-checksums] OK: ${Object.keys(lock.migrations).length} released migrations match ${lock.release} SHA-384 pins, ${sqlFiles.length} SQL files use LF.`,
);
