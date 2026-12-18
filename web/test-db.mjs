// Direct SQLite access for checks that inspect or sabotage an isolated test world.
import { DatabaseSync } from 'node:sqlite';

export function withDb(run, path = process.env.SIAMSCAPE_ACCOUNTS_DB) {
  if (!path) throw Error('Set SIAMSCAPE_ACCOUNTS_DB to an isolated test database.');
  const db = new DatabaseSync(path);
  try {
    db.exec('PRAGMA busy_timeout=2500');
    return run(db);
  } finally {
    db.close();
  }
}

export const execSql = (sql, path) => withDb(db => db.exec(sql), path);

export function issueNativeTicket(name) {
  // Same command the native client uses for loopback profiles.
  return import('node:child_process').then(({execFileSync}) =>
    execFileSync(new URL('../target/debug/siamscape-backend', import.meta.url).pathname,
      ['world:ticket', '--', name], {encoding: 'utf8', cwd: new URL('../backend', import.meta.url).pathname}).trim());
}
