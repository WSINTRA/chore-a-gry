import { createClient } from '@libsql/client'
import { drizzle } from 'drizzle-orm/libsql'
import { migrate } from 'drizzle-orm/libsql/migrator'
import { mkdirSync } from 'node:fs'
import { dirname, join } from 'node:path'
import * as schema from './schema'

export type Db = ReturnType<typeof drizzle<typeof schema>>

/** Opens the database (":memory:" works for tests) and brings its tables up to date. */
export async function openDb(url: string): Promise<Db> {
  if (url.startsWith('file:')) mkdirSync(dirname(url.slice(5)), { recursive: true })
  const db = drizzle(createClient({ url }), { schema })
  await migrate(db, { migrationsFolder: join(import.meta.dirname, '../../drizzle') })
  return db
}
